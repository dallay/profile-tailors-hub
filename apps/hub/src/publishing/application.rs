use super::{
    access::{self, Access, Action, Row, Visibility},
    account_shares,
    accounts::{self, Account, Lock, Profile},
    domain::{Changed, capability, transition},
    infrastructure::{self, driver},
    listing::{self, Calendar, Counts, Window},
    now,
    schedule::{self, Input as ScheduleInput, QUEUE_HORIZON_DAYS, Schedule},
};
use crate::outbox;
use laravel::{
    db::{self, FromRow, Transaction},
    validation::invalid,
};
use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize, serde::Deserialize)]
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
    /// The post's images, in the order they are shown.
    media_ids: Option<Vec<uuid::Uuid>>,
    due: Option<i64>,
    zone: Option<String>,
    /// The account to send through; the caller's own private account for the channel when absent.
    account: Option<uuid::Uuid>,
}

/// A queue slot that pending posts hold, with how many of them. One row per slot, so the page
/// carries at most the schedule's slot count. When exactly one post holds the slot it is named,
/// if the reader may see it: that is the only case where editing a post frees the slot.
#[derive(Serialize, FromRow)]
pub(crate) struct Hold {
    at: i64,
    count: i64,
    post: Option<uuid::Uuid>,
}

/// What the posts page shows for one channel.
pub(crate) struct Page {
    pub posts: Vec<Entry>,
    pub next_cursor: Option<String>,
    pub prev_cursor: Option<String>,
    pub counts: Counts,
    pub calendar: Option<Calendar>,
    /// One entry per pending post holding a candidate slot of the reader's own queue.
    pub held_slots: Vec<Hold>,
    pub connected: bool,
    pub schedule: Schedule,
    pub target: Option<&'static str>,
    pub accounts: Vec<accounts::Listed>,
}

#[derive(Serialize, FromRow)]
pub(crate) struct Listed {
    id: uuid::Uuid,
    revision: i64,
    body: String,
    #[serde(serialize_with = "crate::media::serialize_ids")]
    media_ids: Option<String>,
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
    #[serde(skip)]
    scheduled_by: Option<uuid::Uuid>,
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

impl Listed {
    pub(super) fn id(&self) -> uuid::Uuid {
        self.id
    }
    pub(super) fn due_at(&self) -> Option<i64> {
        self.due_at
    }
}

impl Entry {
    /// `shared` says whether the reader may publish through a shared account on this channel: the
    /// only way a teammate's post goes out.
    pub(super) fn new(access: Access, actor: uuid::Uuid, post: Listed, shared: bool) -> Self {
        let row = Row::stored(post.created_by, &post.visibility);
        let mine = post.created_by == actor;
        Self {
            mine,
            can_delete: access.allows(Action::DeletePost, row),
            can_publish: access.allows(Action::PublishPost, row) && (mine || shared),
            // Whoever scheduled a post may take it back off the account, as its author may.
            can_cancel: access.allows(Action::CancelPost, row) || post.scheduled_by == Some(actor),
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
    /// The member's own schedule for this channel: that of their private account for it.
    fn own_schedule(&self) -> schedule::Key<'static> {
        schedule::Key::Member {
            workspace: self.workspace,
            user: self.user,
            network: self.network(),
        }
    }

    pub async fn read(self, window: Window) -> laravel::Result<Page> {
        db::transaction(async move |tx| {
            let access = access::authorize_read(tx, self).await?;
            let target = infrastructure::delivery_target(self.threads);
            let connected = match target {
                Some(target) => accounts::usable(tx, self, target).await?.is_some(),
                None => false,
            };
            let schedule = schedule::read(tx, self.own_schedule(), false).await?;
            let accounts = accounts::visible(tx, access, self.user, self.workspace).await?;
            let shared = accounts.iter().any(|account| account.shared_for(self.network()));
            // The slots Queue would skip, from the allocator's own occupancy query, limited to the
            // slots the page offers.
            let slots = schedule.upcoming_slots(now(), QUEUE_HORIZON_DAYS);
            let held_slots = match accounts::resolve(tx, access, self, None, Lock::Share).await? {
                Some(account) if !slots.is_empty() => {
                    Self::holds(tx, (&account, self.workspace), &slots, None, self.user).await?
                }
                _ => Vec::new(),
            };
            let read = listing::read(tx, access, self, &window, shared).await?;
            Ok(Page {
                posts: read.posts,
                next_cursor: read.next_cursor,
                prev_cursor: read.prev_cursor,
                counts: read.counts,
                calendar: read.calendar,
                held_slots,
                connected,
                schedule,
                target,
                accounts,
            })
        })
        .await
    }

    pub async fn save_schedule(self, input: ScheduleInput) -> laravel::Result<()> {
        db::transaction(async move |tx| {
            let access = access::authorize(tx, self, Action::View).await?;
            match input.account {
                Some(id) => {
                    let account = accounts::resolve(tx, access, self, Some(id), Lock::Update)
                        .await?
                        .ok_or_else(|| laravel::abort(404))?;
                    access.row(Action::EditSchedule, account.grant.row())?;
                    schedule::save(tx, account.schedule(self.workspace), self.user, input).await
                }
                None => {
                    access::authorize(tx, self, Action::EditSchedule).await?;
                    // The member's schedule for this network moved with the account they shared;
                    // saving it again without naming that account would start an orphan one.
                    if accounts::shared_by(tx, self).await? {
                        return Err(laravel::abort(409));
                    }
                    schedule::save(tx, self.own_schedule(), self.user, input).await
                }
            }
        })
        .await
    }

    pub async fn update_account(self, id: uuid::Uuid, change: accounts::Change) -> laravel::Result<()> {
        db::transaction(async move |tx| {
            let access = access::authorize(tx, self, Action::View).await?;
            accounts::update(tx, access, self.user, (self.workspace, id), change.members_can_publish).await
        })
        .await
    }

    pub async fn remove_account(self, id: uuid::Uuid) -> laravel::Result<()> {
        db::transaction(async move |tx| {
            let access = access::authorize(tx, self, Action::View).await?;
            accounts::remove(tx, access, self.workspace, id).await
        })
        .await
    }

    /// The connector consents to share their account: an owner's shares it, a member's asks.
    pub async fn share_account(self, id: uuid::Uuid) -> laravel::Result<account_shares::Asked> {
        db::transaction(async move |tx| {
            let access = access::authorize(tx, self, Action::View).await?;
            account_shares::ask(tx, access, self.workspace, id).await
        })
        .await
    }

    pub async fn connect(self, profile: Option<Profile>) -> laravel::Result<()> {
        db::transaction(async move |tx| {
            let action = if profile.is_some() {
                Action::Connect
            } else {
                Action::Disconnect
            };
            access::authorize(tx, self, action).await?;
            match profile {
                Some(profile) => {
                    let target = infrastructure::delivery_target(self.threads).ok_or_else(|| laravel::abort(503))?;
                    accounts::connect(tx, self, profile, target).await?;
                }
                None => accounts::disconnect(tx, self).await?,
            }
            Ok(())
        })
        .await
    }

    /// The slots of `account` that a pending post already holds, whoever wrote it. A post queued
    /// by code from before accounts holds no account, and holds a slot of the private account the
    /// worker would send it through.
    /// The pending posts of an account's queue at exactly the given slot instants, one row per post.
    /// A legacy post queued before accounts existed counts for its author's private account.
    async fn holds(
        tx: &mut Transaction<'_>,
        (account, account_workspace): (&Account, uuid::Uuid),
        slots: &[i64],
        except: Option<uuid::Uuid>,
        reader: uuid::Uuid,
    ) -> laravel::Result<Vec<Hold>> {
        tx.query(
            "SELECT d.due_at AS at, count(*) AS count,
                    CASE WHEN count(*)=1 THEN
                        max(CASE WHEN p.visibility='workspace' OR p.created_by=$9 THEN d.post_id::text END)::uuid
                    END AS post
             FROM publications d JOIN posts p ON p.id=d.post_id
             WHERE d.workspace_id=$8 AND d.network=$6
             AND (d.account_id=$1 OR ($4 AND d.account_id IS NULL AND p.user_id=$5 AND d.subject=$7))
             AND d.state IN ('scheduled','queued','publishing') AND d.due_at = ANY(ARRAY(SELECT jsonb_array_elements_text($2::text::jsonb)::bigint))
             AND d.post_id IS DISTINCT FROM $3
             GROUP BY d.due_at ORDER BY d.due_at",
        )
        .bind(account.id)
        .bind(slots.to_vec())
        .bind(except)
        .bind(account.grant.visibility == Visibility::Private)
        .bind(account.grant.connector)
        .bind(&account.provider)
        .bind(&account.subject)
        .bind(account_workspace)
        .bind(reader)
        .select_as::<Hold>()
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
                    "SELECT p.created_by,p.visibility,p.revision,d.state,d.account_id,d.scheduled_by FROM posts p JOIN publications d ON d.post_id=p.id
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
            let pending = matches!(state.as_str(), "scheduled" | "queued");
            // Whoever scheduled a pending post may cancel it like its author, while they see it.
            let scheduler = pending && found.try_get::<Option<uuid::Uuid>>("scheduled_by")? == Some(self.user);
            let cancel = if scheduler { Action::View } else { Action::CancelPost };
            let action = post_action(&input.action);
            access.row(if action == Action::CancelPost { cancel } else { action }, row)?;
            // Saving a post that is waiting to be sent takes it off the queue, so it needs the
            // right to cancel it as well.
            if pending {
                access.row(cancel, row)?;
                // A member takes their post off an account only while they may publish through it.
                if !access.is_owner()
                    && let Some(account) = found.try_get::<Option<uuid::Uuid>>("account_id")?
                    && let Some(account) = accounts::find(tx, self.workspace, account, Lock::Share).await?
                    && !access.may_use(account.grant)
                {
                    return Err(laravel::abort(403));
                }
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
        (state, account): (&str, Option<&Account>),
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
        let account = target.and(account);
        let publisher = account.map(|_| self.user);
        let (account, subject) = account.map(|account| (account.id, account.subject.clone())).unzip();
        let zone = input.zone.as_deref().unwrap_or("UTC");
        let valid = tx
            .query("SELECT name FROM pg_timezone_names WHERE name=$1")
            .bind(zone)
            .select_one()
            .await?;
        if valid.is_none() {
            return Err(laravel::abort(422));
        }
        let images = input.media_ids.as_deref().unwrap_or_default();
        let list = images.iter().map(uuid::Uuid::to_string).collect::<Vec<_>>().join(",");
        let unique: std::collections::HashSet<_> = images.iter().collect();
        if images.len() > capability(self.threads).max_media || unique.len() != images.len() {
            return Err(laravel::abort(422));
        }
        if !images.is_empty() {
            let found = tx
                .query("SELECT created_by,visibility FROM media_files WHERE workspace_id=$1 AND id=ANY(string_to_array($2,',')::uuid[]) FOR SHARE")
                .bind(self.workspace)
                .bind(&list)
                .select()
                .await?;
            if found.len() != images.len() {
                return Err(laravel::abort(404));
            }
            for found in found {
                let image = Row::stored(found.try_get("created_by")?, &found.try_get::<String>("visibility")?);
                access.row(Action::ReadMedia, image)?;
                // A post and its images are seen by the same people: everyone who reads a shared
                // post can read its images, and a private post never reveals a shared image in use.
                if post.visibility != image.visibility {
                    return Err(laravel::abort(422));
                }
            }
        }
        // `media_id` keeps the cover image for a rollback to the single-image release.
        tx.query("UPDATE posts SET body=$1,revision=revision+1,media_id=$3,idea=$4,updated_by=$5 WHERE id=$2")
            .bind(body)
            .bind(id)
            .bind(images.first().copied())
            .bind(input.action == "idea")
            .bind(self.user)
            .statement()
            .await?;
        tx.query("DELETE FROM post_media WHERE post_id=$1")
            .bind(id)
            .statement()
            .await?;
        if !images.is_empty() {
            tx.query(
                "INSERT INTO post_media(post_id,workspace_id,media_id,position)
                 SELECT $1,$2,media::uuid,(position-1)::smallint FROM unnest(string_to_array($3,',')) WITH ORDINALITY AS i(media,position)",
            )
            .bind(id)
            .bind(self.workspace)
            .bind(&list)
            .statement()
            .await?;
        }
        tx.query("UPDATE publications SET state=$1,due_at=$2,zone=$3,subject=$4,driver=$5,error=NULL,external_id=NULL,delivery_target=COALESCE($6,delivery_target),account_id=$8,scheduled_by=$9 WHERE post_id=$7")
            .bind(state)
            .bind(due)
            .bind(zone)
            .bind(subject)
            .bind(driver(self.threads))
            .bind(target)
            .bind(id)
            .bind(account)
            .bind(publisher)
            .statement()
            .await?;
        Ok(())
    }

    pub async fn edit(self, mut input: Edit) -> laravel::Result<uuid::Uuid> {
        db::transaction(async move |tx| {
            let access = access::authorize(tx, self, post_action(&input.action)).await?;
            if input.id.is_none()
                && !matches!(
                    input.action.as_str(),
                    "idea" | "save" | "publish" | "schedule" | "queue"
                )
            {
                return Err(laravel::abort(422));
            }
            let (id, previous, post) = self.lock_or_create(tx, access, &input).await?;
            let sending = matches!(input.action.as_str(), "publish" | "schedule" | "queue");
            // Resolved after the post, so a missing post or a stale revision keeps its 404/409.
            // Queue requests lock the account for update, so they serialize on it and the
            // occupancy read below already sees every slot an earlier request took.
            let account = if sending {
                let target = infrastructure::delivery_target(self.threads).ok_or_else(|| laravel::abort(409))?;
                if input.expected_delivery_target.as_deref() != Some(target) {
                    return Err(laravel::abort(409));
                }
                let lock = if input.action == "queue" {
                    Lock::Update
                } else {
                    Lock::Share
                };
                let account = accounts::resolve(tx, access, self, input.account, lock)
                    .await?
                    .ok_or_else(|| laravel::abort(409))?;
                if account.provider != self.network() {
                    return Err(laravel::abort(422));
                }
                if !account.delivers(self, target) {
                    return Err(laravel::abort(409));
                }
                Some(account)
            } else {
                None
            };
            let queue = match (&account, input.action == "queue") {
                (Some(account), true) => Some(schedule::read(tx, account.schedule(self.workspace), true).await?),
                _ => None,
            };
            if let Some(account) = &account {
                access.publish_through(post, account.grant)?;
            }
            let state = transition(&previous, &input.action).ok_or_else(|| laravel::abort(409))?;
            // Allocate only after the post is locked and may be queued, so a missing post, a stale
            // revision or a repeated request key keeps its 404/409 even when the queue is full.
            if let Some(schedule) = queue {
                let now = now();
                if schedule.upcoming_slots(now, QUEUE_HORIZON_DAYS).is_empty() {
                    return Err(laravel::abort(409));
                }
                let held = account.as_ref().ok_or_else(|| laravel::abort(409))?;
                let slots = schedule.upcoming_slots(now, QUEUE_HORIZON_DAYS);
                let taken: Vec<i64> = Self::holds(tx, (held, self.workspace), &slots, Some(id), self.user)
                    .await?
                    .into_iter()
                    .map(|hold| hold.at)
                    .collect();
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
                _ => {
                    self.write(tx, access, (id, post), &input, (state, account.as_ref()))
                        .await?
                }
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
    let expired_connections = accounts::expired(tx, workspace, user, now).await?;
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
