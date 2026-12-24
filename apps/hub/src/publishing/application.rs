use super::{
    access::{self, Access, Action, Row, Visibility},
    domain::{Changed, capability, transition},
    infrastructure::{self, driver},
    now,
    schedule::{self, Input as ScheduleInput, QUEUE_HORIZON_DAYS, Schedule},
};
use crate::outbox;
use laravel::{
    db::{self, FromRow, Transaction},
    validation::invalid,
};
use serde::Serialize;

#[derive(Clone, Copy, Serialize, serde::Deserialize)]
pub(crate) struct Author {
    pub workspace: uuid::Uuid,
    pub user: uuid::Uuid,
    pub threads: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct Edit {
    pub action: String,
    pub id: Option<uuid::Uuid>,
    revision: Option<i64>,
    request_key: Option<String>,
    driver: Option<String>,
    expected_delivery_target: Option<String>,
    body: Option<String>,
    media_id: Option<uuid::Uuid>,
    due: Option<i64>,
    zone: Option<String>,
}

#[derive(Serialize, FromRow)]
pub(crate) struct Listed {
    id: uuid::Uuid,
    revision: i64,
    body: String,
    media_id: Option<uuid::Uuid>,
    idea: bool,
    state: String,
    due_at: Option<i64>,
    zone: Option<String>,
    external_id: Option<String>,
    error: Option<String>,
    driver: Option<String>,
    visibility: String,
    /// The author's display name; attribution only.
    author: String,
    #[serde(skip)]
    created_by: uuid::Uuid,
}

/// A post on the posts page, with what the reader may do to it. The flags only shape the page;
/// every request is decided again on the server.
#[derive(Serialize)]
pub(crate) struct Entry {
    #[serde(flatten)]
    post: Listed,
    mine: bool,
    can_delete: bool,
    can_publish: bool,
    can_cancel: bool,
}

impl Entry {
    fn new(access: Access, actor: uuid::Uuid, post: Listed) -> Self {
        let row = Row::stored(post.created_by, &post.visibility);
        Self {
            mine: post.created_by == actor,
            can_delete: access.allows(Action::DeletePost, row),
            can_publish: access.allows(Action::PublishPost, row),
            can_cancel: access.allows(Action::CancelPost, row),
            post,
        }
    }
}

/// The action a post edit needs on the post it touches.
fn post_action(action: &str) -> Action {
    match action {
        "schedule" | "queue" | "publish" => Action::PublishPost,
        "cancel" => Action::CancelPost,
        "delete" => Action::DeletePost,
        _ => Action::EditPost,
    }
}

#[derive(FromRow)]
pub(crate) struct OverviewPost {
    pub id: uuid::Uuid,
    pub body: String,
    pub network: String,
    pub due_at: Option<i64>,
    pub zone: Option<String>,
}

#[derive(FromRow)]
pub(crate) struct OverviewAttention {
    pub state: String,
    pub network: Option<String>,
    pub count: i64,
}

pub(crate) struct Overview {
    pub drafts: Vec<OverviewPost>,
    pub upcoming: Vec<OverviewPost>,
    pub attention: Vec<OverviewAttention>,
    pub published_last_7_days: i64,
}

impl Author {
    pub fn network(self) -> &'static str {
        if self.threads { "threads" } else { "linkedin" }
    }
    pub async fn read(self) -> laravel::Result<(Vec<Entry>, bool, Schedule, Option<&'static str>)> {
        db::transaction(async move |tx| {
            let access = access::authorize(tx, self, Action::View).await?;
            let target = infrastructure::delivery_target(self.threads);
            let connected = match target {
                Some(target) => self.subject(tx, target).await?.is_some(),
                None => false,
            };
            let schedule = schedule::read(tx, self.workspace, self.user, self.network(), false).await?;
            let entries = tx
                .query(
                    // The actor reads rows shared with the workspace and their own private ones.
                    "SELECT p.id,p.revision,p.body,p.media_id,p.idea,d.state,d.due_at,d.zone,d.external_id,d.error,d.driver,
                     p.visibility,p.created_by,u.name AS author
             FROM posts p JOIN publications d ON d.post_id=p.id JOIN users u ON u.id=p.created_by
             WHERE p.workspace_id=$1 AND (p.visibility='workspace' OR p.created_by=$2) AND p.network=$3
             ORDER BY p.id DESC",
                )
                .bind(self.workspace)
                .bind(self.user)
                .bind(self.network())
                .select_as::<Listed>()
                .await?
                .into_iter()
                .map(|post| Entry::new(access, self.user, post))
                .collect();
            Ok((entries, connected, schedule, target))
        })
        .await
    }

    pub async fn save_schedule(self, input: ScheduleInput) -> laravel::Result<()> {
        db::transaction(async move |tx| {
            access::authorize(tx, self, Action::EditSchedule).await?;
            schedule::save(tx, self.workspace, self.user, self.network(), input).await
        })
        .await
    }

    async fn subject(self, tx: &mut Transaction<'_>, target: &str) -> laravel::Result<Option<String>> {
        let subject = tx
            .query(
                "SELECT subject FROM social_connections
             WHERE workspace_id=$1 AND user_id=$2 AND driver=$3 AND expires_at>$4 AND network=$5 AND delivery_target=$6",
            )
            .bind(self.workspace)
            .bind(self.user)
            .bind(driver(self.threads))
            .bind(now())
            .bind(self.network())
            .bind(target)
            .scalar()
            .await?;
        Ok(subject)
    }

    pub async fn connect(self, profile: Option<(String, String, i64)>) -> laravel::Result<()> {
        db::transaction(async move |tx| {
            let action = if profile.is_some() { Action::Connect } else { Action::Disconnect };
            access::authorize(tx, self, action).await?;
            if let Some((subject, token, expires)) = profile {
                let target = infrastructure::delivery_target(self.threads).ok_or_else(|| laravel::abort(503))?;
                let encrypted = laravel::crypt::encrypt_string(&token)?;
                tx.query(
                    "INSERT INTO social_connections(workspace_id,user_id,driver,subject,credential,expires_at,network,delivery_target,created_by,updated_by)
                     VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$2,$2) ON CONFLICT(workspace_id,user_id,network) DO UPDATE SET
                     driver=excluded.driver,subject=excluded.subject,credential=excluded.credential,
                     expires_at=excluded.expires_at,delivery_target=excluded.delivery_target,updated_by=excluded.updated_by",
                )
                .bind(self.workspace)
                .bind(self.user)
                .bind(driver(self.threads))
                .bind(subject)
                .bind(encrypted)
                .bind(expires)
                .bind(self.network())
                .bind(target)
                .statement()
                .await?;
            } else {
                tx.query("DELETE FROM social_connections WHERE workspace_id=$1 AND user_id=$2 AND network=$3")
                    .bind(self.workspace)
                    .bind(self.user)
                    .bind(self.network())
                    .statement()
                    .await?;
                tx.query(
                    "UPDATE publications SET state='cancelled' WHERE state IN ('queued','scheduled')
                     AND post_id IN (SELECT id FROM posts WHERE workspace_id=$1 AND user_id=$2 AND network=$3)",
                )
                .bind(self.workspace)
                .bind(self.user)
                .bind(self.network())
                .statement()
                .await?;
            }
            Ok(())
        })
        .await
    }

    async fn occupied_slots(
        self,
        tx: &mut Transaction<'_>,
        after: i64,
        except: Option<uuid::Uuid>,
    ) -> laravel::Result<Vec<i64>> {
        tx.query(
            "SELECT d.due_at FROM posts p JOIN publications d ON d.post_id=p.id
             WHERE p.workspace_id=$1 AND p.user_id=$2 AND p.network=$3
             AND d.state IN ('scheduled','queued','publishing') AND d.due_at>$4 AND p.id IS DISTINCT FROM $5",
        )
        .bind(self.workspace)
        .bind(self.user)
        .bind(self.network())
        .bind(after)
        .bind(except)
        .select_as::<i64>()
        .await
    }

    async fn lock_or_create(
        self,
        tx: &mut Transaction<'_>,
        access: Access,
        input: &Edit,
    ) -> laravel::Result<(uuid::Uuid, String, Row)> {
        if let Some(id) = input.id {
            let found = tx
                .query(
                    "SELECT p.created_by,p.visibility,p.revision,d.state FROM posts p JOIN publications d ON d.post_id=p.id
                 WHERE p.id=$1 AND p.workspace_id=$2 AND p.network=$3 FOR UPDATE",
                )
                .bind(id)
                .bind(self.workspace)
                .bind(self.network())
                .select_one()
                .await?
                .ok_or_else(|| laravel::abort(404))?;
            let row = Row::stored(found.try_get("created_by")?, &found.try_get::<String>("visibility")?);
            let state: String = found.try_get("state")?;
            access.row(post_action(&input.action), row)?;
            // Saving a post that is waiting to be sent takes it off the queue, so it needs the
            // right to cancel it as well.
            if matches!(state.as_str(), "scheduled" | "queued") {
                access.row(Action::CancelPost, row)?;
            }
            let revision: i64 = found.try_get("revision")?;
            if input.revision != Some(revision) {
                return Err(laravel::abort(409));
            }
            return Ok((id, state, row));
        }
        let key = input
            .request_key
            .as_deref()
            .filter(|s| (1..=64).contains(&s.len()))
            .ok_or_else(|| laravel::abort(422))?;
        let id: uuid::Uuid = tx
            .query(
                "INSERT INTO posts(workspace_id,user_id,body,request_key,network,created_by,updated_by,visibility)
                 VALUES($1,$2,'',$3,$4,$2,$2,'workspace')
             ON CONFLICT(workspace_id,user_id,request_key) DO NOTHING RETURNING id",
            )
            .bind(self.workspace)
            .bind(self.user)
            .bind(key)
            .bind(self.network())
            .scalar()
            .await?
            .ok_or_else(|| laravel::abort(409))?;
        tx.query("INSERT INTO publications(post_id,state) VALUES($1,'draft')")
            .bind(id)
            .statement()
            .await?;
        let row = Row {
            author: self.user,
            visibility: Visibility::Workspace,
        };
        Ok((id, String::from("draft"), row))
    }

    async fn write(
        self,
        tx: &mut Transaction<'_>,
        access: Access,
        (id, post): (uuid::Uuid, Row),
        input: &Edit,
        state: &str,
    ) -> laravel::Result<()> {
        let body = input.body.as_deref().unwrap_or("").trim();
        if !capability(self.threads).accepts_text(body) {
            return Err(laravel::abort(422));
        }
        let due = match state {
            "scheduled" => Some(
                input
                    .due
                    .filter(|d| *d > now() && *d < 253402300800)
                    .ok_or_else(|| laravel::abort(422))?,
            ),
            "queued" => Some(now()),
            _ => None,
        };
        let target = if due.is_some() {
            if input.driver.as_deref() != Some(driver(self.threads)) {
                return Err(laravel::abort(409));
            }
            Some(infrastructure::delivery_target(self.threads).ok_or_else(|| laravel::abort(409))?)
        } else {
            None
        };
        let subject = if let Some(target) = target {
            Some(self.subject(tx, target).await?.ok_or_else(|| laravel::abort(409))?)
        } else {
            None
        };
        let zone = input.zone.as_deref().unwrap_or("UTC");
        let valid = tx
            .query("SELECT name FROM pg_timezone_names WHERE name=$1")
            .bind(zone)
            .select_one()
            .await?;
        if valid.is_none() {
            return Err(laravel::abort(422));
        }
        if let Some(file) = input.media_id {
            let found = tx
                .query("SELECT created_by,visibility FROM media_files WHERE id=$1 AND workspace_id=$2")
                .bind(file)
                .bind(self.workspace)
                .select_one()
                .await?
                .ok_or_else(|| laravel::abort(404))?;
            let image = Row::stored(found.try_get("created_by")?, &found.try_get::<String>("visibility")?);
            access.row(Action::ReadMedia, image)?;
            // A post and its image are seen by the same people: everyone who reads a shared post
            // can read its image, and a private post never reveals that a shared image is in use.
            if post.visibility != image.visibility {
                return Err(laravel::abort(422));
            }
        }
        tx.query("UPDATE posts SET body=$1,revision=revision+1,media_id=$3,idea=$4,updated_by=$5 WHERE id=$2")
            .bind(body)
            .bind(id)
            .bind(input.media_id)
            .bind(input.action == "idea")
            .bind(self.user)
            .statement()
            .await?;
        tx.query("UPDATE publications SET state=$1,due_at=$2,zone=$3,subject=$4,driver=$5,error=NULL,external_id=NULL,delivery_target=COALESCE($6,delivery_target) WHERE post_id=$7")
            .bind(state)
            .bind(due)
            .bind(zone)
            .bind(subject)
            .bind(driver(self.threads))
            .bind(target)
            .bind(id)
            .statement()
            .await?;
        Ok(())
    }

    pub async fn edit(self, mut input: Edit) -> laravel::Result<uuid::Uuid> {
        db::transaction(async move |tx| {
            let access = access::authorize(tx, self, post_action(&input.action)).await?;
            if matches!(input.action.as_str(), "publish" | "schedule" | "queue") {
                let target = infrastructure::delivery_target(self.threads).ok_or_else(|| laravel::abort(409))?;
                if input.expected_delivery_target.as_deref() != Some(target) {
                    return Err(laravel::abort(409));
                }
            }
            // Queue requests lock the channel schedule before the post, so they serialize on it
            // and the occupancy read below already sees every slot an earlier request took.
            let queue = if input.action == "queue" {
                Some(schedule::read(tx, self.workspace, self.user, self.network(), true).await?)
            } else {
                None
            };
            if input.id.is_none()
                && !matches!(
                    input.action.as_str(),
                    "idea" | "save" | "publish" | "schedule" | "queue"
                )
            {
                return Err(laravel::abort(422));
            }
            let (id, previous, post) = self.lock_or_create(tx, access, &input).await?;
            let state = transition(&previous, &input.action).ok_or_else(|| laravel::abort(409))?;
            // Allocate only after the post is locked and may be queued, so a missing post, a stale
            // revision or a repeated request key keeps its 404/409 even when the queue is full.
            if let Some(schedule) = queue {
                let now = now();
                if schedule.upcoming_slots(now, QUEUE_HORIZON_DAYS).is_empty() {
                    return Err(laravel::abort(409));
                }
                let taken = self.occupied_slots(tx, now, Some(id)).await?;
                let Some(slot) = schedule.first_free_slot(now, &taken) else {
                    invalid!(due => "No free posting slot in the next 14 days.");
                };
                input.due = Some(slot);
                input.zone = Some(schedule.time_zone);
                input.driver = Some(driver(self.threads).into());
            }
            match state {
                "deleted" => {
                    tx.query("DELETE FROM posts WHERE id=$1").bind(id).statement().await?;
                }
                "cancelled" => {
                    tx.query("UPDATE publications SET state='cancelled' WHERE post_id=$1")
                        .bind(id)
                        .statement()
                        .await?;
                    tx.query("UPDATE posts SET revision=revision+1,updated_by=$2 WHERE id=$1")
                        .bind(id)
                        .bind(self.user)
                        .statement()
                        .await?;
                }
                _ => self.write(tx, access, (id, post), &input, state).await?,
            }
            let event = Changed {
                workspace_id: self.workspace,
                post_id: id,
                action: format!("post_{state}"),
            };
            outbox::enqueue(tx, &event).await?;
            Ok(id)
        })
        .await
    }
}

pub(crate) async fn overview(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    now: i64,
) -> laravel::Result<Overview> {
    let actor = Author {
        workspace,
        user,
        threads: false,
    };
    access::authorize(tx, actor, Action::View).await?;

    let drafts = tx
        .query(
            "SELECT p.id,p.body,p.network,d.due_at,d.zone
             FROM posts p JOIN publications d ON d.post_id=p.id
             WHERE p.workspace_id=$1 AND (p.visibility='workspace' OR p.created_by=$2) AND d.state='draft' AND NOT p.idea
             ORDER BY p.id DESC LIMIT 5",
        )
        .bind(workspace)
        .bind(user)
        .select_as::<OverviewPost>()
        .await?;
    let upcoming = tx
        .query(
            "SELECT p.id,p.body,p.network,d.due_at,d.zone
             FROM posts p JOIN publications d ON d.post_id=p.id
             WHERE p.workspace_id=$1 AND (p.visibility='workspace' OR p.created_by=$2) AND d.state IN ('scheduled','queued') AND d.due_at>$3
             ORDER BY d.due_at,p.id LIMIT 5",
        )
        .bind(workspace)
        .bind(user)
        .bind(now)
        .select_as::<OverviewPost>()
        .await?;
    let mut attention = tx
        .query(
            "SELECT d.state,p.network,COUNT(*) AS count
             FROM posts p JOIN publications d ON d.post_id=p.id
             WHERE p.workspace_id=$1 AND (p.visibility='workspace' OR p.created_by=$2) AND d.state IN ('failed','uncertain')
             GROUP BY d.state,p.network ORDER BY d.state,p.network",
        )
        .bind(workspace)
        .bind(user)
        .select_as::<OverviewAttention>()
        .await?;
    let expired_connections = tx
        .query("SELECT network FROM social_connections WHERE workspace_id=$1 AND user_id=$2 AND expires_at<=$3 ORDER BY network")
        .bind(workspace)
        .bind(user)
        .bind(now)
        .select_as::<String>()
        .await?;
    attention.extend(expired_connections.into_iter().map(|network| OverviewAttention {
        state: "disconnected".into(),
        network: Some(network),
        count: 1,
    }));
    let published_last_7_days: i64 = tx
        .query(
            "SELECT COUNT(DISTINCT p.id) AS count
             FROM posts p JOIN publications d ON d.post_id=p.id
             JOIN publication_attempts a ON a.post_id=p.id
             WHERE p.workspace_id=$1 AND (p.visibility='workspace' OR p.created_by=$2) AND d.state='published'
             AND a.outcome='published' AND a.started_at >= $3",
        )
        .bind(workspace)
        .bind(user)
        .bind(now - 7 * 24 * 60 * 60)
        .scalar()
        .await?
        .unwrap_or_default();

    Ok(Overview {
        drafts,
        upcoming,
        attention,
        published_last_7_days,
    })
}
