//! Step 4 of `docs/architecture/social-ownership-and-accounts.md`: an author moves their own
//! private posts, ideas and images to the workspace.
//!
//! The author consents by asking; a member's request then waits for an owner's approval, and an
//! owner's own applies at once. Every moved row gets an audit row. An owner may undo a transfer:
//! rows nobody changed since go back to private, the others stay shared and are reported.
//! Connections and posting schedules move with channel accounts in step 5.

use super::{
    access::{self, Access, Action, Row, Visibility},
    application::Author,
    now,
};
use laravel::db::{self, Transaction};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct Ask {
    posts: bool,
    ideas: bool,
    media: bool,
    dry_run: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct Verdict {
    approve: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct Undo {
    dry_run: bool,
}

#[derive(Clone, Copy)]
struct Kinds {
    posts: bool,
    ideas: bool,
    media: bool,
}

/// Something that would break the rule that a post's image has the post's visibility, or a
/// transfer that would move nothing. `count` is how many rows it concerns.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Blocker {
    pub code: String,
    pub count: i64,
}

/// What a transfer would move. Connections and schedules are counted but move only in step 5.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Preview {
    pub posts: i64,
    pub ideas: i64,
    pub media: i64,
    pub connections: i64,
    pub schedules: i64,
    pub blockers: Vec<Blocker>,
}

/// What an undo would do: rows it restores to private and rows it keeps shared because they
/// changed after the transfer (or went away).
#[derive(Debug, PartialEq, Eq, Serialize)]
pub(crate) struct UndoPreview {
    pub restore_posts: usize,
    pub restore_media: usize,
    pub kept_posts: usize,
    pub kept_media: usize,
    pub missing: usize,
    pub blockers: Vec<Blocker>,
}

#[derive(Serialize)]
pub(crate) struct Listed {
    id: uuid::Uuid,
    author: String,
    mine: bool,
    status: String,
    preview: Preview,
    requested_at: i64,
    decided_at: Option<i64>,
    undone_at: Option<i64>,
    can_decide: bool,
    can_undo: bool,
}

#[derive(Default, Serialize)]
pub(crate) struct Overview {
    /// The caller's own private rows, which only they may ask to move.
    private: Preview,
    requests: Vec<Listed>,
}

/// Bounds the request history rendered in Preferences; newest rows come first.
const MAX_LISTED_REQUESTS: i64 = 100;

/// The outcome of asking: the dry run, a request waiting for approval, or an applied transfer.
#[derive(Serialize)]
pub(crate) struct Asked {
    id: Option<uuid::Uuid>,
    status: &'static str,
    preview: Preview,
}

struct Request {
    author: uuid::Uuid,
    status: String,
    kinds: Kinds,
}

impl Request {
    fn row(&self) -> Row {
        // Owners and the author see a request; `Access::sees_request` hides it from the rest.
        Row {
            author: self.author,
            visibility: Visibility::Workspace,
        }
    }
}

async fn private_counts(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    author: uuid::Uuid,
    kinds: Kinds,
) -> laravel::Result<Preview> {
    let counts = tx
        .query(
            "SELECT
               (SELECT count(*) FROM posts WHERE workspace_id=$1 AND created_by=$2 AND visibility='private'
                  AND $3) AS posts,
               (SELECT count(*) FROM ideas WHERE workspace_id=$1 AND created_by=$2 AND visibility='private'
                  AND $4) AS ideas,
               (SELECT count(*) FROM media_files WHERE workspace_id=$1 AND created_by=$2 AND visibility='private'
                  AND $5) AS media,
               (SELECT count(*) FROM social_accounts WHERE workspace_id=$1 AND connected_by=$2 AND visibility='private') AS connections,
               (SELECT count(*) FROM social_posting_schedules WHERE workspace_id=$1 AND user_id=$2) AS schedules",
        )
        .bind(workspace)
        .bind(author)
        .bind(kinds.posts)
        .bind(kinds.ideas)
        .bind(kinds.media)
        .select_one()
        .await?
        .ok_or_else(|| laravel::Error::msg("transfer preview returned no row"))?;
    Ok(Preview {
        posts: counts.try_get("posts")?,
        ideas: counts.try_get("ideas")?,
        media: counts.try_get("media")?,
        connections: counts.try_get("connections")?,
        schedules: counts.try_get("schedules")?,
        blockers: Vec::new(),
    })
}

async fn preview(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    author: uuid::Uuid,
    kinds: Kinds,
) -> laravel::Result<Preview> {
    let mut preview = private_counts(tx, workspace, author, kinds).await?;
    let blocked = tx
        .query(
            // A moved post or idea whose private image stays behind, and a moved image that a
            // private post or idea left behind still uses: either would pair a shared row with a
            // private one.
            "SELECT
               (SELECT count(DISTINCT p.id) FROM posts p JOIN post_media i ON i.post_id=p.id
                 JOIN media_files m ON m.id=i.media_id
                 WHERE p.workspace_id=$1 AND p.created_by=$2 AND p.visibility='private' AND $3
                   AND m.visibility='private' AND NOT $5)
               + (SELECT count(DISTINCT d.id) FROM ideas d JOIN idea_media i ON i.idea_id=d.id
                 JOIN media_files m ON m.id=i.media_id
                 WHERE d.workspace_id=$1 AND d.created_by=$2 AND d.visibility='private' AND $4
                   AND m.visibility='private' AND NOT $5) AS posts_need_images,
               (SELECT count(*) FROM media_files m
                 WHERE m.workspace_id=$1 AND m.created_by=$2 AND m.visibility='private' AND $5
                   AND (EXISTS(SELECT FROM post_media i JOIN posts p ON p.id=i.post_id
                                WHERE i.media_id=m.id AND p.visibility='private' AND NOT $3)
                     OR EXISTS(SELECT FROM idea_media i JOIN ideas d ON d.id=i.idea_id
                                WHERE i.media_id=m.id AND d.visibility='private' AND NOT $4))) AS images_used_elsewhere",
        )
        .bind(workspace)
        .bind(author)
        .bind(kinds.posts)
        .bind(kinds.ideas)
        .bind(kinds.media)
        .select_one()
        .await?
        .ok_or_else(|| laravel::Error::msg("transfer blockers returned no row"))?;
    for code in ["posts_need_images", "images_used_elsewhere"] {
        let count: i64 = blocked.try_get(code)?;
        if count > 0 {
            preview.blockers.push(Blocker {
                code: code.into(),
                count,
            });
        }
    }
    if preview.posts + preview.ideas + preview.media == 0 {
        preview.blockers.push(Blocker {
            code: "nothing_to_share".into(),
            count: 0,
        });
    }
    Ok(preview)
}

/// Moves the author's private rows of the chosen kinds and audits each one. The caller holds the
/// workspace lock, which every Social write takes first, so no edit or removal runs in between.
async fn apply(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    id: uuid::Uuid,
    request: &Request,
    actor: uuid::Uuid,
) -> laravel::Result<Preview> {
    let preview = preview(tx, workspace, request.author, request.kinds).await?;
    if !preview.blockers.is_empty() {
        return Err(laravel::abort(409));
    }
    tx.query(
        "WITH moved AS (
            UPDATE posts SET visibility='workspace'
             WHERE workspace_id=$1 AND created_by=$2 AND visibility='private' AND $3
            RETURNING id, revision)
         INSERT INTO social_transfers(request_id,entity,entity_id,previous_visibility,revision,moved_by,moved_at)
         SELECT $4,'post',id,'private',revision,$5,$6 FROM moved",
    )
    .bind(workspace)
    .bind(request.author)
    .bind(request.kinds.posts)
    .bind(id)
    .bind(actor)
    .bind(now())
    .statement()
    .await?;
    tx.query(
        "WITH moved AS (
            UPDATE ideas SET visibility='workspace'
             WHERE workspace_id=$1 AND created_by=$2 AND visibility='private' AND $3
            RETURNING id, revision)
         INSERT INTO social_transfers(request_id,entity,entity_id,previous_visibility,revision,moved_by,moved_at)
         SELECT $4,'idea',id,'private',revision,$5,$6 FROM moved",
    )
    .bind(workspace)
    .bind(request.author)
    .bind(request.kinds.ideas)
    .bind(id)
    .bind(actor)
    .bind(now())
    .statement()
    .await?;
    tx.query(
        "WITH moved AS (
            UPDATE media_files SET visibility='workspace'
             WHERE workspace_id=$1 AND created_by=$2 AND visibility='private' AND $3
            RETURNING id)
         INSERT INTO social_transfers(request_id,entity,entity_id,previous_visibility,moved_by,moved_at)
         SELECT $4,'media',id,'private',$5,$6 FROM moved",
    )
    .bind(workspace)
    .bind(request.author)
    .bind(request.kinds.media)
    .bind(id)
    .bind(actor)
    .bind(now())
    .statement()
    .await?;
    Ok(preview)
}

async fn lock_request(
    tx: &mut Transaction<'_>,
    access: Access,
    workspace: uuid::Uuid,
    id: uuid::Uuid,
) -> laravel::Result<Request> {
    let found = tx
        .query(
            "SELECT author_id,status,posts,ideas,media FROM social_transfer_requests
             WHERE id=$1 AND workspace_id=$2 FOR UPDATE",
        )
        .bind(id)
        .bind(workspace)
        .select_one()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let request = Request {
        author: found.try_get("author_id")?,
        status: found.try_get("status")?,
        kinds: Kinds {
            posts: found.try_get("posts")?,
            ideas: found.try_get("ideas")?,
            media: found.try_get("media")?,
        },
    };
    if !access.sees_request(request.author) {
        return Err(laravel::abort(404));
    }
    Ok(request)
}

/// The caller's own private rows and the requests they may see, with counts only: no other
/// author's private row is named.
pub(crate) async fn overview_in_tx(
    tx: &mut Transaction<'_>,
    access: Access,
    actor: Author,
) -> laravel::Result<Overview> {
    let all = Kinds {
        posts: true,
        ideas: true,
        media: true,
    };
    let private = private_counts(tx, actor.workspace, actor.user, all).await?;
    let rows = tx
        .query(
            "SELECT r.id,r.author_id,u.name,r.status,r.preview::text AS preview,r.requested_at,
                    r.decided_at,r.undone_at
             FROM social_transfer_requests r JOIN users u ON u.id=r.author_id
             WHERE r.workspace_id=$1 AND (r.author_id=$2 OR $3)
             ORDER BY r.requested_at DESC, r.id DESC
             LIMIT $4",
        )
        .bind(actor.workspace)
        .bind(actor.user)
        .bind(access.is_owner())
        .bind(MAX_LISTED_REQUESTS)
        .select()
        .await?;
    let mut requests = Vec::with_capacity(rows.len());
    for row in rows {
        let author: uuid::Uuid = row.try_get("author_id")?;
        let status: String = row.try_get("status")?;
        let shown = Row {
            author,
            visibility: Visibility::Workspace,
        };
        requests.push(Listed {
            id: row.try_get("id")?,
            author: row.try_get("name")?,
            mine: author == actor.user,
            can_decide: status == "pending" && access.allows(Action::DecideTransfer, shown),
            can_undo: status == "applied" && access.allows(Action::UndoTransfer, shown),
            status,
            preview: serde_json::from_str(&row.try_get::<String>("preview")?)?,
            requested_at: row.try_get("requested_at")?,
            decided_at: row.try_get("decided_at")?,
            undone_at: row.try_get("undone_at")?,
        });
    }
    Ok(Overview { private, requests })
}

pub(crate) async fn overview(actor: Author) -> laravel::Result<Overview> {
    db::transaction(async move |tx| {
        let access = access::authorize_read(tx, actor).await?;
        overview_in_tx(tx, access, actor).await
    })
    .await
}

/// The author asks to move their own private rows. An owner's request applies at once; a
/// member's waits for an owner. Asking again while a request waits returns that request.
pub(crate) async fn ask(actor: Author, input: Ask) -> laravel::Result<Asked> {
    db::transaction(async move |tx| {
        let access = access::authorize(tx, actor, Action::RequestTransfer).await?;
        let kinds = Kinds {
            posts: input.posts,
            ideas: input.ideas,
            media: input.media,
        };
        let preview = preview(tx, actor.workspace, actor.user, kinds).await?;
        if input.dry_run {
            return Ok(Asked {
                id: None,
                status: "preview",
                preview,
            });
        }
        let waiting = tx
            .query(
                "SELECT id,preview::text FROM social_transfer_requests
                 WHERE workspace_id=$1 AND author_id=$2 AND status='pending'",
            )
            .bind(actor.workspace)
            .bind(actor.user)
            .select_one()
            .await?;
        if let Some(waiting) = waiting {
            return Ok(Asked {
                id: Some(waiting.try_get("id")?),
                status: "pending",
                preview: serde_json::from_str(&waiting.try_get::<String>("preview")?)?,
            });
        }
        if !preview.blockers.is_empty() {
            return Err(laravel::abort(409));
        }
        let owner = access.is_owner();
        let id: uuid::Uuid = tx
            .query(
                "INSERT INTO social_transfer_requests(workspace_id,author_id,posts,ideas,media,status,preview,
                    requested_at,decided_by,decided_at)
                 VALUES ($1,$2,$3,$4,$5,$6,CAST($7 AS jsonb),$8,$9,$10) RETURNING id",
            )
            .bind(actor.workspace)
            .bind(actor.user)
            .bind(kinds.posts)
            .bind(kinds.ideas)
            .bind(kinds.media)
            .bind(if owner { "applied" } else { "pending" })
            .bind(serde_json::to_string(&preview)?)
            .bind(now())
            .bind(owner.then_some(actor.user))
            .bind(owner.then(now))
            .scalar()
            .await?
            .ok_or_else(|| laravel::Error::msg("transfer request insert returned no id"))?;
        if !owner {
            return Ok(Asked {
                id: Some(id),
                status: "pending",
                preview,
            });
        }
        let request = Request {
            author: actor.user,
            status: "applied".into(),
            kinds,
        };
        let preview = apply(tx, actor.workspace, id, &request, actor.user).await?;
        Ok(Asked {
            id: Some(id),
            status: "applied",
            preview,
        })
    })
    .await
}

/// What deciding did: the request moved on, or approval found blockers and it keeps waiting.
pub(crate) enum Decided {
    Done(Asked),
    Blocked(Preview),
}

/// An owner approves or rejects a member's waiting request. Approving moves what is private
/// now; if something blocks the move, nothing moves and the fresh dry run says why.
pub(crate) async fn decide(actor: Author, id: uuid::Uuid, input: Verdict) -> laravel::Result<Decided> {
    db::transaction(async move |tx| {
        let access = access::authorize(tx, actor, Action::View).await?;
        let request = lock_request(tx, access, actor.workspace, id).await?;
        access.row(Action::DecideTransfer, request.row())?;
        if request.status != "pending" {
            return Err(laravel::abort(409));
        }
        if input.approve {
            let fresh = preview(tx, actor.workspace, request.author, request.kinds).await?;
            if !fresh.blockers.is_empty() {
                return Ok(Decided::Blocked(fresh));
            }
        }
        let (status, preview) = if input.approve {
            ("applied", apply(tx, actor.workspace, id, &request, actor.user).await?)
        } else {
            let frozen = tx
                .query("SELECT preview::text FROM social_transfer_requests WHERE id=$1")
                .bind(id)
                .scalar::<String>()
                .await?
                .ok_or_else(|| laravel::abort(404))?;
            ("rejected", serde_json::from_str(&frozen)?)
        };
        tx.query("UPDATE social_transfer_requests SET status=$2,decided_by=$3,decided_at=$4 WHERE id=$1")
            .bind(id)
            .bind(status)
            .bind(actor.user)
            .bind(now())
            .statement()
            .await?;
        Ok(Decided::Done(Asked {
            id: Some(id),
            status,
            preview,
        }))
    })
    .await
}

/// A moved post that still exists, as it is now.
struct MovedPost {
    id: uuid::Uuid,
    unchanged: bool,
    media: Vec<uuid::Uuid>,
}

/// A moved image that still exists, as it is now, with every post that uses it.
struct MovedImage {
    id: uuid::Uuid,
    unchanged: bool,
    used_by: Vec<uuid::Uuid>,
}

/// The moved rows an undo may make private again. A post qualifies when nobody changed it and
/// every image it uses qualifies too; an image qualifies when nobody changed it and only
/// qualifying posts use it. Each rule can disqualify rows for the other, so it runs to a fixpoint.
fn restorable(posts: &[MovedPost], images: &[MovedImage]) -> (HashSet<uuid::Uuid>, HashSet<uuid::Uuid>) {
    let mut kept_posts: HashSet<_> = posts.iter().filter(|post| post.unchanged).map(|post| post.id).collect();
    let mut kept_images: HashSet<_> = images
        .iter()
        .filter(|image| image.unchanged)
        .map(|image| image.id)
        .collect();
    loop {
        let before = (kept_posts.len(), kept_images.len());
        kept_posts.retain(|id| {
            posts
                .iter()
                .find(|post| post.id == *id)
                .is_none_or(|post| post.media.iter().all(|media| kept_images.contains(media)))
        });
        kept_images.retain(|id| {
            images
                .iter()
                .find(|image| image.id == *id)
                .is_some_and(|image| image.used_by.iter().all(|post| kept_posts.contains(post)))
        });
        if (kept_posts.len(), kept_images.len()) == before {
            return (kept_posts, kept_images);
        }
    }
}

/// An owner undoes an applied transfer. The dry run reports what would happen; applying makes
/// the unchanged rows private again, records each row's outcome and keeps the rest shared.
pub(crate) async fn undo(actor: Author, id: uuid::Uuid, input: Undo) -> laravel::Result<UndoPreview> {
    db::transaction(async move |tx| {
        let access = access::authorize(tx, actor, Action::View).await?;
        let request = lock_request(tx, access, actor.workspace, id).await?;
        access.row(Action::UndoTransfer, request.row())?;
        if request.status != "applied" {
            return Err(laravel::abort(409));
        }
        let audited = tx
            .query("SELECT entity,entity_id,revision FROM social_transfers WHERE request_id=$1")
            .bind(id)
            .select()
            .await?;
        // Posts and ideas undo alike: each keeps its revision and its images.
        let mut current_posts: HashMap<uuid::Uuid, (String, i64, Vec<uuid::Uuid>)> = HashMap::new();
        for sql in [
            "SELECT p.id,p.visibility,p.revision,
                (SELECT string_agg(i.media_id::text,',') FROM post_media i WHERE i.post_id=p.id) AS media_ids
             FROM posts p
             JOIN social_transfers t ON t.entity='post' AND t.entity_id=p.id
             WHERE t.request_id=$1 FOR UPDATE OF p",
            "SELECT d.id,d.visibility,d.revision,
                (SELECT string_agg(i.media_id::text,',') FROM idea_media i WHERE i.idea_id=d.id) AS media_ids
             FROM ideas d
             JOIN social_transfers t ON t.entity='idea' AND t.entity_id=d.id
             WHERE t.request_id=$1 FOR UPDATE OF d",
        ] {
            for row in tx.query(sql).bind(id).select().await? {
                current_posts.insert(
                    row.try_get("id")?,
                    (row.try_get("visibility")?, row.try_get("revision")?, crate::media::ids(row.try_get("media_ids")?)),
                );
            }
        }
        let current_images: HashMap<uuid::Uuid, String> = tx
            .query(
                "SELECT m.id,m.visibility FROM media_files m
                 JOIN social_transfers t ON t.entity='media' AND t.entity_id=m.id
                 WHERE t.request_id=$1 FOR UPDATE OF m",
            )
            .bind(id)
            .select()
            .await?
            .into_iter()
            .map(|row| Ok((row.try_get("id")?, row.try_get("visibility")?)))
            .collect::<laravel::Result<_>>()?;
        let mut users: HashMap<uuid::Uuid, Vec<uuid::Uuid>> = HashMap::new();
        for row in tx
            .query(
                "SELECT i.post_id AS id,i.media_id FROM post_media i
                 JOIN social_transfers t ON t.entity='media' AND t.entity_id=i.media_id
                 WHERE t.request_id=$1
                 UNION ALL
                 SELECT i.idea_id,i.media_id FROM idea_media i
                 JOIN social_transfers t ON t.entity='media' AND t.entity_id=i.media_id
                 WHERE t.request_id=$1",
            )
            .bind(id)
            .select()
            .await?
        {
            users.entry(row.try_get("media_id")?).or_default().push(row.try_get("id")?);
        }

        let (mut posts, mut images, mut missing) = (Vec::new(), Vec::new(), Vec::new());
        for row in &audited {
            let entity_id: uuid::Uuid = row.try_get("entity_id")?;
            if row.try_get::<String>("entity")? != "media" {
                let revision: Option<i64> = row.try_get("revision")?;
                match current_posts.get(&entity_id) {
                    Some((visibility, now_revision, media)) => posts.push(MovedPost {
                        id: entity_id,
                        unchanged: visibility == "workspace" && Some(*now_revision) == revision,
                        media: media.clone(),
                    }),
                    None => missing.push(entity_id),
                }
            } else {
                match current_images.get(&entity_id) {
                    Some(visibility) => images.push(MovedImage {
                        id: entity_id,
                        unchanged: visibility == "workspace",
                        used_by: users.remove(&entity_id).unwrap_or_default(),
                    }),
                    None => missing.push(entity_id),
                }
            }
        }
        let (restore_posts, restore_images) = restorable(&posts, &images);
        let mut blockers = Vec::new();
        // Restored rows would be private to someone who can no longer see them.
        if !access::is_member(tx, actor.workspace, request.author).await? {
            blockers.push(Blocker {
                code: "author_left".into(),
                count: 0,
            });
        }
        let preview = UndoPreview {
            restore_posts: restore_posts.len(),
            restore_media: restore_images.len(),
            kept_posts: posts.len() - restore_posts.len(),
            kept_media: images.len() - restore_images.len(),
            missing: missing.len(),
            blockers,
        };
        if input.dry_run {
            return Ok(preview);
        }
        if !preview.blockers.is_empty() {
            return Err(laravel::abort(409));
        }
        let outcomes = posts
            .iter()
            .map(|post| (post.id, restore_posts.contains(&post.id)))
            .chain(images.iter().map(|image| (image.id, restore_images.contains(&image.id))));
        for (entity_id, restored) in outcomes {
            tx.query("UPDATE social_transfers SET undo_outcome=$3 WHERE request_id=$1 AND entity_id=$2")
                .bind(id)
                .bind(entity_id)
                .bind(if restored { "restored" } else { "changed" })
                .statement()
                .await?;
        }
        for entity_id in &missing {
            tx.query("UPDATE social_transfers SET undo_outcome='missing' WHERE request_id=$1 AND entity_id=$2")
                .bind(id)
                .bind(*entity_id)
                .statement()
                .await?;
        }
        tx.query(
            "UPDATE posts SET visibility='private' WHERE id IN
               (SELECT entity_id FROM social_transfers WHERE request_id=$1 AND entity='post' AND undo_outcome='restored')",
        )
        .bind(id)
        .statement()
        .await?;
        tx.query(
            "UPDATE ideas SET visibility='private' WHERE id IN
               (SELECT entity_id FROM social_transfers WHERE request_id=$1 AND entity='idea' AND undo_outcome='restored')",
        )
        .bind(id)
        .statement()
        .await?;
        tx.query(
            "UPDATE media_files SET visibility='private' WHERE id IN
               (SELECT entity_id FROM social_transfers WHERE request_id=$1 AND entity='media' AND undo_outcome='restored')",
        )
        .bind(id)
        .statement()
        .await?;
        tx.query("UPDATE social_transfer_requests SET status='undone',undone_by=$2,undone_at=$3 WHERE id=$1")
            .bind(id)
            .bind(actor.user)
            .bind(now())
            .statement()
            .await?;
        Ok(preview)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u128) -> uuid::Uuid {
        uuid::Uuid::from_u128(n)
    }

    #[test]
    fn unchanged_rows_are_restored_with_their_images() {
        let posts = [
            MovedPost {
                id: id(1),
                unchanged: true,
                media: vec![id(10)],
            },
            MovedPost {
                id: id(2),
                unchanged: true,
                media: vec![],
            },
        ];
        let images = [MovedImage {
            id: id(10),
            unchanged: true,
            used_by: vec![id(1)],
        }];
        let (posts, images) = restorable(&posts, &images);
        assert_eq!(posts, HashSet::from([id(1), id(2)]));
        assert_eq!(images, HashSet::from([id(10)]));
    }

    #[test]
    fn a_change_keeps_every_row_that_shares_an_image_with_it_shared() {
        // Post 2 changed and uses image 10, so image 10 stays shared, and post 1, which uses it
        // too, must stay shared with it. Post 3 is independent and goes back.
        let posts = [
            MovedPost {
                id: id(1),
                unchanged: true,
                media: vec![id(10)],
            },
            MovedPost {
                id: id(2),
                unchanged: false,
                media: vec![id(10)],
            },
            MovedPost {
                id: id(3),
                unchanged: true,
                media: vec![],
            },
        ];
        let images = [MovedImage {
            id: id(10),
            unchanged: true,
            used_by: vec![id(1), id(2)],
        }];
        let (posts, images) = restorable(&posts, &images);
        assert_eq!(posts, HashSet::from([id(3)]));
        assert!(images.is_empty());
    }

    #[test]
    fn an_image_used_by_a_post_outside_the_transfer_stays_shared_with_its_posts() {
        // Another member's shared post (99) now uses image 10.
        let posts = [MovedPost {
            id: id(1),
            unchanged: true,
            media: vec![id(10)],
        }];
        let images = [MovedImage {
            id: id(10),
            unchanged: true,
            used_by: vec![id(1), id(99)],
        }];
        let (posts, images) = restorable(&posts, &images);
        assert!(posts.is_empty());
        assert!(images.is_empty());
    }
}
