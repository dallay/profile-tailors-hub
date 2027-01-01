use super::{
    access::{self, Access, Action, Row, Visibility},
    account_shares,
    accounts::{self, Account, Lock, Profile},
    domain::{Capability, Changed, MAX_DRAFT_CHARACTERS, MAX_DRAFT_MEDIA, accepts_draft_text, capability, transition},
    infrastructure::{self, driver},
    listing::{self, Calendar, Counts, Window},
    now,
    schedule::{self, Input as ScheduleInput, QUEUE_HORIZON_DAYS, Schedule},
    transfer,
};
use crate::outbox;
use laravel::{
    db::{self, FromRow, Transaction},
    validation::invalid,
};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
    sync::{Arc, Mutex},
};

#[derive(Clone, Copy, Debug, Serialize, serde::Deserialize)]
pub(crate) struct Author {
    pub workspace: uuid::Uuid,
    pub user: uuid::Uuid,
    pub threads: bool,
}

#[laravel::input]
pub(crate) struct ThreadItemInput {
    pub body: String,
    pub media_ids: Option<Vec<uuid::Uuid>>,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct ListedThreadItem {
    pub position: i16,
    pub body: String,
    pub media_ids: Vec<uuid::Uuid>,
    pub state: String,
    pub external_id: Option<String>,
    pub error: Option<String>,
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
    /// Ordered thread items for Threads posts; item 0 stays synchronized with `body` and `media_ids`.
    thread_items: Option<Vec<ThreadItemInput>>,
    due: Option<i64>,
    zone: Option<String>,
    /// The account to send through; the caller's own private account for the channel when absent.
    account: Option<uuid::Uuid>,
}

/// A queue slot that pending posts hold, with how many of them. One row per slot, so the page
/// carries at most the schedule's slot count. When exactly one post holds the slot it is named,
/// if the reader may see it: that is the only case where editing a post frees the slot.
#[derive(Clone, Serialize, FromRow)]
pub(crate) struct Hold {
    at: i64,
    count: i64,
    post: Option<uuid::Uuid>,
}

/// Metadata the composer needs for one workspace channel.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ChannelSummary {
    pub network: &'static str,
    pub connected: bool,
    /// Whether the resolved account has permission to publish chained replies on this channel.
    pub supports_replies: bool,
    /// The account the reader's posts on this channel go out through unless they pick another.
    pub account: Option<uuid::Uuid>,
    /// Whether the reader may change that account's posting schedule.
    pub schedule_editable: bool,
    pub driver: &'static str,
    pub delivery_target: Option<&'static str>,
    pub schedule: Schedule,
    pub upcoming_slots: Vec<i64>,
    pub held_slots: Vec<Hold>,
    pub capabilities: Capability,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Channels {
    pub linkedin: ChannelSummary,
    pub threads: ChannelSummary,
}

#[derive(Clone, Copy)]
pub(crate) enum NetworkScope {
    Single(Author),
    All { workspace: uuid::Uuid, user: uuid::Uuid },
}

impl NetworkScope {
    pub(crate) fn base_author(self) -> Author {
        match self {
            Self::Single(author) => author,
            Self::All { workspace, user } => Author {
                workspace,
                user,
                threads: false,
            },
        }
    }

    pub(crate) fn network_name(self) -> &'static str {
        match self {
            Self::Single(author) => author.network(),
            Self::All { .. } => "all",
        }
    }
}

/// Which sections of the Publishing page to load in the read transaction.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PageSections {
    pub listing: bool,
    pub accounts: bool,
    pub linkedin_schedule: bool,
    pub threads_schedule: bool,
    pub linkedin_holds: bool,
    pub threads_holds: bool,
    pub transfers: bool,
    pub account_shares: bool,
}

impl PageSections {
    pub(crate) fn full(preferences: bool) -> Self {
        Self {
            listing: true,
            accounts: true,
            linkedin_schedule: true,
            threads_schedule: true,
            linkedin_holds: true,
            threads_holds: true,
            transfers: preferences,
            account_shares: preferences,
        }
    }
}

/// What the posts page shows for one channel or across all channels.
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
    pub channels: Channels,
    pub transfers: transfer::Overview,
    pub account_shares: Vec<account_shares::Listed>,
}

#[derive(Serialize, FromRow)]
pub(crate) struct Listed {
    id: uuid::Uuid,
    network: String,
    revision: i64,
    body: String,
    #[serde(serialize_with = "crate::media::serialize_ids")]
    media_ids: Option<String>,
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
    /// The account it goes out through, once scheduled; editing it keeps that account.
    account_id: Option<uuid::Uuid>,
}

/// A post on the posts page, with what the reader may do to it. The flags only shape the page;
/// every request is decided again on the server.
#[derive(Serialize)]
pub(crate) struct Entry {
    #[serde(flatten)]
    post: Listed,
    thread_items: Vec<ListedThreadItem>,
    mine: bool,
    can_delete: bool,
    can_publish: bool,
    can_cancel: bool,
}

impl Listed {
    pub(super) fn id(&self) -> uuid::Uuid {
        self.id
    }
    pub(super) fn network(&self) -> &str {
        &self.network
    }
    pub(super) fn due_at(&self) -> Option<i64> {
        self.due_at
    }
}

impl Entry {
    /// `shared` says whether the reader may publish through a shared account on this channel: the
    /// only way a teammate's post goes out.
    pub(super) fn new(
        access: Access,
        actor: uuid::Uuid,
        post: Listed,
        thread_items: Vec<ListedThreadItem>,
        shared: bool,
    ) -> Self {
        let row = Row::stored(post.created_by, &post.visibility);
        let mine = post.created_by == actor;
        Self {
            mine,
            can_delete: access.allows(Action::DeletePost, row),
            can_publish: access.allows(Action::PublishPost, row) && (mine || shared),
            // Whoever scheduled a post may take it back off the account, as its author may.
            can_cancel: access.allows(Action::CancelPost, row) || post.scheduled_by == Some(actor),
            post,
            thread_items,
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

    async fn channel_summary(
        self,
        tx: &mut Transaction<'_>,
        access: Access,
        current: i64,
        account: Option<&Account>,
        need_schedule: bool,
        need_holds: bool,
    ) -> laravel::Result<ChannelSummary> {
        let target = infrastructure::delivery_target(self.threads);
        let connected = match (account, target) {
            (Some(account), Some(target)) => account.delivers(self, target),
            _ => false,
        };
        // Held slots only exist when an account is resolved; skip schedule reads when neither
        // schedule metadata nor account-backed held slots are needed.
        let (schedule, upcoming_slots, held_slots) = if need_schedule || (need_holds && account.is_some()) {
            let schedule_key = account.map_or_else(|| self.own_schedule(), |account| account.schedule(self.workspace));
            let schedule = schedule::read(tx, schedule_key, false).await?;
            let upcoming_slots = schedule.upcoming_slots(current, QUEUE_HORIZON_DAYS);
            let held_slots = match account {
                Some(account) if need_holds && !upcoming_slots.is_empty() => {
                    Self::holds(tx, (account, self.workspace), &upcoming_slots, None, self.user).await?
                }
                _ => Vec::new(),
            };
            (schedule, upcoming_slots, held_slots)
        } else {
            (Schedule::default(), Vec::new(), Vec::new())
        };
        let schedule_editable = account.is_none_or(|account| access.allows(Action::EditSchedule, account.grant.row()));
        let supports_replies = account.is_none_or(Account::supports_replies);
        Ok(ChannelSummary {
            network: self.network(),
            connected,
            supports_replies,
            account: account.map(|account| account.id),
            schedule_editable,
            driver: driver(self.threads),
            delivery_target: target,
            schedule,
            upcoming_slots,
            held_slots,
            capabilities: capability(self.threads),
        })
    }

    pub async fn read(self, window: Window) -> laravel::Result<Page> {
        read_page(NetworkScope::Single(self), window).await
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

    /// Asks for an early look at an account's profile, as when its picture no longer loads.
    pub async fn refresh_account_profile(self, id: uuid::Uuid) -> laravel::Result<()> {
        db::transaction(async move |tx| {
            let access = access::authorize(tx, self, Action::View).await?;
            super::profiles::request_refresh(tx, access, (self.workspace, id)).await
        })
        .await
    }

    /// Makes a shared account private to its connector again.
    pub async fn unshare_account(self, id: uuid::Uuid) -> laravel::Result<()> {
        db::transaction(async move |tx| {
            let access = access::authorize(tx, self, Action::View).await?;
            accounts::unshare(tx, access, self.user, (self.workspace, id)).await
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
        (previous, state, account): (&str, &str, Option<&Account>),
    ) -> laravel::Result<()> {
        let cap = capability(self.threads);
        let sending = matches!(input.action.as_str(), "publish" | "schedule" | "queue");
        let max_media = if sending { cap.max_media } else { MAX_DRAFT_MEDIA };
        let items: Vec<(String, Vec<uuid::Uuid>)> = match input.thread_items.as_deref() {
            Some(raw_items) if !raw_items.is_empty() => {
                if (!self.threads && raw_items.len() > 1) || raw_items.len() > cap.max_thread_items {
                    return Err(laravel::abort(422));
                }
                let mut normalized = Vec::with_capacity(raw_items.len());
                for item in raw_items {
                    let trimmed = item.body.trim();
                    let text_ok = if sending {
                        cap.accepts_text(trimmed)
                    } else {
                        accepts_draft_text(trimmed)
                    };
                    if !text_ok {
                        return Err(laravel::abort(422));
                    }
                    let media_ids = item.media_ids.as_deref().unwrap_or_default();
                    let unique: std::collections::HashSet<_> = media_ids.iter().collect();
                    if media_ids.len() > max_media || unique.len() != media_ids.len() {
                        return Err(laravel::abort(422));
                    }
                    normalized.push((trimmed.to_owned(), media_ids.to_vec()));
                }
                normalized
            }
            Some(_) => return Err(laravel::abort(422)),
            None => {
                let body = input.body.as_deref().unwrap_or("").trim();
                let text_ok = if sending {
                    cap.accepts_text(body)
                } else {
                    accepts_draft_text(body)
                };
                if !text_ok {
                    return Err(laravel::abort(422));
                }
                let images = input.media_ids.as_deref().unwrap_or_default();
                let unique: std::collections::HashSet<_> = images.iter().collect();
                if images.len() > max_media || unique.len() != images.len() {
                    return Err(laravel::abort(422));
                }
                vec![(body.to_owned(), images.to_vec())]
            }
        };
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
        if self.threads
            && due.is_some()
            && items.len() > 1
            && account.is_some_and(|account| !account.supports_replies())
        {
            invalid!(threads => "Reconnect Threads to grant reply permissions before publishing or scheduling a multi-post thread.");
        }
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
        let all_images: Vec<uuid::Uuid> = items
            .iter()
            .flat_map(|(_, media)| media.iter().copied())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        if !all_images.is_empty() {
            let all_list = all_images
                .iter()
                .map(uuid::Uuid::to_string)
                .collect::<Vec<_>>()
                .join(",");
            let found = tx
                .query("SELECT created_by,visibility FROM media_files WHERE workspace_id=$1 AND id=ANY(string_to_array($2,',')::uuid[]) FOR SHARE")
                .bind(self.workspace)
                .bind(&all_list)
                .select()
                .await?;
            if found.len() != all_images.len() {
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
        let (root_body, root_images) = &items[0];
        let root_list = root_images
            .iter()
            .map(uuid::Uuid::to_string)
            .collect::<Vec<_>>()
            .join(",");
        // `media_id` keeps the cover image for a rollback to the single-image release.
        tx.query("UPDATE posts SET body=$1,revision=revision+1,media_id=$3,updated_by=$4 WHERE id=$2")
            .bind(root_body)
            .bind(id)
            .bind(root_images.first().copied())
            .bind(self.user)
            .statement()
            .await?;
        tx.query("DELETE FROM post_media WHERE post_id=$1")
            .bind(id)
            .statement()
            .await?;
        if !root_images.is_empty() {
            tx.query(
                "INSERT INTO post_media(post_id,workspace_id,media_id,position)
                 SELECT $1,$2,media::uuid,(position-1)::smallint FROM unnest(string_to_array($3,',')) WITH ORDINALITY AS i(media,position)",
            )
            .bind(id)
            .bind(self.workspace)
            .bind(&root_list)
            .statement()
            .await?;
        }
        // Preserve already-published prefix checkpoints when retrying a failed multi-post thread.
        let preserved = if self.threads && previous == "failed" && items.len() > 1 {
            load_published_checkpoints(tx, id).await?
        } else {
            Vec::new()
        };
        tx.query("DELETE FROM post_thread_items WHERE post_id=$1")
            .bind(id)
            .statement()
            .await?;
        let mut preserved_root_external: Option<String> = None;
        if self.threads && items.len() > 1 {
            let mut prefix_intact = true;
            for (index, (item_body, item_media)) in items.iter().enumerate() {
                let checkpoint = if prefix_intact {
                    preserved.get(index).filter(|saved| {
                        saved.position == index as i16 && &saved.body == item_body && &saved.media_ids == item_media
                    })
                } else {
                    None
                };
                if checkpoint.is_none() {
                    prefix_intact = false;
                }
                let (item_state, item_external, item_published_at) = match checkpoint {
                    Some(saved) => {
                        if index == 0 {
                            preserved_root_external = Some(saved.external_id.clone());
                        }
                        ("published", Some(saved.external_id.as_str()), saved.published_at)
                    }
                    None => ("pending", None, None),
                };
                tx.query(
                    "INSERT INTO post_thread_items(post_id,workspace_id,position,body,state,external_id,published_at)
                     VALUES($1,$2,$3,$4,$5,$6,$7)",
                )
                .bind(id)
                .bind(self.workspace)
                .bind(index as i16)
                .bind(item_body)
                .bind(item_state)
                .bind(item_external)
                .bind(item_published_at)
                .statement()
                .await?;
                if !item_media.is_empty() {
                    let media_list = item_media
                        .iter()
                        .map(uuid::Uuid::to_string)
                        .collect::<Vec<_>>()
                        .join(",");
                    tx.query(
                        "INSERT INTO post_thread_item_media(post_id,item_position,workspace_id,media_id,position)
                         SELECT $1,$2,$3,media::uuid,(position-1)::smallint
                         FROM unnest(string_to_array($4,',')) WITH ORDINALITY AS i(media,position)",
                    )
                    .bind(id)
                    .bind(index as i16)
                    .bind(self.workspace)
                    .bind(&media_list)
                    .statement()
                    .await?;
                }
            }
        }
        tx.query("UPDATE publications SET state=$1,due_at=$2,zone=$3,subject=$4,driver=$5,error=NULL,external_id=$10,delivery_target=COALESCE($6,delivery_target),account_id=$8,scheduled_by=$9 WHERE post_id=$7")
            .bind(state)
            .bind(due)
            .bind(zone)
            .bind(subject)
            .bind(driver(self.threads))
            .bind(target)
            .bind(id)
            .bind(account)
            .bind(publisher)
            .bind(preserved_root_external)
            .statement()
            .await?;
        Ok(())
    }

    pub async fn edit(self, mut input: Edit) -> laravel::Result<uuid::Uuid> {
        db::transaction(async move |tx| {
            let access = access::authorize(tx, self, post_action(&input.action)).await?;
            if input.id.is_none() && !matches!(input.action.as_str(), "save" | "publish" | "schedule" | "queue") {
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
                    self.write(tx, access, (id, post), &input, (&previous, state, account.as_ref()))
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

pub(crate) async fn read_page(scope: NetworkScope, window: Window) -> laravel::Result<Page> {
    read_page_sections(scope, window, PageSections::full(false)).await
}

pub(crate) async fn read_page_sections(
    scope: NetworkScope,
    window: Window,
    sections: PageSections,
) -> laravel::Result<Page> {
    db::transaction(async move |tx| {
        let base = scope.base_author();
        let access = access::authorize_read(tx, base).await?;
        let current = now();
        let linkedin_author = Author {
            workspace: base.workspace,
            user: base.user,
            threads: false,
        };
        let threads_author = Author {
            workspace: base.workspace,
            user: base.user,
            threads: true,
        };
        let visible_accounts = if sections.accounts {
            Some(accounts::load_visible(tx, access, base.user, base.workspace).await?)
        } else {
            None
        };
        let linkedin = linkedin_author
            .channel_summary(
                tx,
                access,
                current,
                visible_accounts
                    .as_ref()
                    .and_then(|loaded| loaded.linkedin_default.as_ref()),
                sections.linkedin_schedule,
                sections.linkedin_holds,
            )
            .await?;
        let threads = threads_author
            .channel_summary(
                tx,
                access,
                current,
                visible_accounts
                    .as_ref()
                    .and_then(|loaded| loaded.threads_default.as_ref()),
                sections.threads_schedule,
                sections.threads_holds,
            )
            .await?;
        let accounts = visible_accounts.map(|loaded| loaded.listed).unwrap_or_default();
        let shared = (
            accounts.iter().any(|account| account.shared_for("linkedin")),
            accounts.iter().any(|account| account.shared_for("threads")),
        );
        let read = if sections.listing {
            let listing_scope = listing::Scope {
                workspace: base.workspace,
                user: base.user,
                network: match scope {
                    NetworkScope::Single(author) => Some(author.network()),
                    NetworkScope::All { .. } => None,
                },
            };
            listing::read(tx, access, listing_scope, &window, shared).await?
        } else {
            listing::Read {
                posts: Vec::new(),
                next_cursor: None,
                prev_cursor: None,
                counts: Counts::default(),
                calendar: None,
            }
        };
        let transfers = if sections.transfers {
            transfer::overview_in_tx(tx, access, base).await?
        } else {
            transfer::Overview::default()
        };
        let account_shares = if sections.account_shares {
            account_shares::list_in_tx(tx, access, base).await?
        } else {
            Vec::new()
        };
        let (connected, schedule, held_slots, target) = match scope {
            NetworkScope::Single(author) if author.threads => (
                threads.connected,
                threads.schedule.clone(),
                threads.held_slots.clone(),
                threads.delivery_target,
            ),
            NetworkScope::Single(_) => (
                linkedin.connected,
                linkedin.schedule.clone(),
                linkedin.held_slots.clone(),
                linkedin.delivery_target,
            ),
            NetworkScope::All { .. } => (
                linkedin.connected || threads.connected,
                linkedin.schedule.clone(),
                Vec::new(),
                linkedin.delivery_target.or(threads.delivery_target),
            ),
        };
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
            channels: Channels { linkedin, threads },
            transfers,
            account_shares,
        })
    })
    .await
}

#[laravel::input]
pub(crate) struct BatchChannel {
    pub network: String,
    pub body: Option<String>,
    pub driver: Option<String>,
    pub expected_delivery_target: Option<String>,
    pub account: Option<uuid::Uuid>,
    /// Images for this channel alone; without it the channel uses the batch's shared images.
    pub media_ids: Option<Vec<uuid::Uuid>>,
    /// Ordered thread items for Threads; ignored/rejected for non-thread channels.
    pub thread_items: Option<Vec<ThreadItemInput>>,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct BatchCreate {
    pub action: String,
    pub request_key: Option<String>,
    pub body: Option<String>,
    pub media_id: Option<uuid::Uuid>,
    pub media_ids: Option<Vec<uuid::Uuid>>,
    pub due: Option<i64>,
    pub zone: Option<String>,
    #[serde(default)]
    pub channels: Vec<BatchChannel>,
}

#[derive(Serialize)]
pub(crate) struct CreatedPost {
    pub network: &'static str,
    pub id: uuid::Uuid,
}

#[derive(Debug)]
pub(crate) struct BatchFailure {
    pub conflict: bool,
    pub message: &'static str,
    pub errors: BTreeMap<String, Vec<String>>,
}

/// Derives a distinct, deterministic `<= 64`-byte request key per channel so multi-channel batch
/// inserts satisfy the `(workspace_id, user_id, request_key)` uniqueness constraint.
pub(crate) fn derive_request_key(base: &str, network: &str) -> String {
    let candidate = format!("{base}:{network}");
    if candidate.len() <= 64 {
        return candidate;
    }
    let digest = Sha256::digest(candidate.as_bytes());
    let mut hex = String::with_capacity(64);
    for byte in digest {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

struct PreparedChannel {
    author: Author,
    request_key: String,
    body: String,
    due: Option<i64>,
    zone: String,
    target: Option<&'static str>,
    account: Option<Account>,
    images: Vec<uuid::Uuid>,
    thread_items: Vec<(String, Vec<uuid::Uuid>)>,
}

struct PublishedCheckpoint {
    position: i16,
    body: String,
    external_id: String,
    published_at: Option<i64>,
    media_ids: Vec<uuid::Uuid>,
}

async fn load_published_checkpoints(
    tx: &mut Transaction<'_>,
    post_id: uuid::Uuid,
) -> laravel::Result<Vec<PublishedCheckpoint>> {
    #[derive(FromRow)]
    struct SavedRow {
        position: i16,
        body: String,
        external_id: String,
        published_at: Option<i64>,
        media_ids: Option<String>,
    }
    let rows = tx
        .query(
            "SELECT i.position,i.body,i.external_id,i.published_at,
                (SELECT string_agg(m.media_id::text,',' ORDER BY m.position)
                 FROM post_thread_item_media m
                 WHERE m.post_id=i.post_id AND m.item_position=i.position) AS media_ids
             FROM post_thread_items i
             WHERE i.post_id=$1 AND i.state='published' AND i.external_id IS NOT NULL
             ORDER BY i.position",
        )
        .bind(post_id)
        .select_as::<SavedRow>()
        .await?;
    Ok(rows
        .into_iter()
        .map(|row| PublishedCheckpoint {
            position: row.position,
            body: row.body,
            external_id: row.external_id,
            published_at: row.published_at,
            media_ids: crate::media::ids(row.media_ids),
        })
        .collect())
}

fn push_error(errors: &mut BTreeMap<String, Vec<String>>, key: &str, message: impl Into<String>) {
    errors.entry(key.to_owned()).or_default().push(message.into());
}

pub(crate) async fn batch_create(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    input: BatchCreate,
) -> laravel::Result<Result<Vec<CreatedPost>, BatchFailure>> {
    let mut pre_errors = BTreeMap::new();
    if !matches!(input.action.as_str(), "save" | "publish" | "schedule" | "queue") {
        push_error(&mut pre_errors, "action", "Unsupported publishing action.");
    }
    let base_key = match input.request_key.as_deref().filter(|s| (1..=64).contains(&s.len())) {
        Some(key) => key.to_owned(),
        None => {
            push_error(&mut pre_errors, "request_key", "Missing or invalid request key.");
            String::new()
        }
    };
    if input.channels.is_empty() {
        push_error(&mut pre_errors, "channels", "Select at least one channel.");
    }
    let mut seen_networks = BTreeSet::new();
    for channel in &input.channels {
        match channel.network.as_str() {
            "linkedin" | "threads" => {
                if !seen_networks.insert(channel.network.as_str()) {
                    push_error(
                        &mut pre_errors,
                        &channel.network,
                        "Each channel can only be included once per batch.",
                    );
                }
            }
            _ => push_error(&mut pre_errors, "channels", "Unsupported network."),
        }
    }
    if !pre_errors.is_empty() {
        return Ok(Err(BatchFailure {
            conflict: false,
            message: "Check the selected channels and try again.",
            errors: pre_errors,
        }));
    }

    // Lock accounts in deterministic network order so concurrent multi-channel queue batches never deadlock.
    let mut channels = input.channels;
    channels.sort_by(|left, right| left.network.cmp(&right.network));
    let action = input.action;
    let shared_body = input.body;
    let shared_images = input.media_ids.unwrap_or_else(|| input.media_id.into_iter().collect());
    // The images each channel actually attaches (including any Threads reply items).
    let mut attached: Vec<&[uuid::Uuid]> = Vec::new();
    for channel in &channels {
        if let Some(items) = channel.thread_items.as_ref() {
            for item in items {
                attached.push(item.media_ids.as_deref().unwrap_or_default());
            }
        } else {
            attached.push(channel.media_ids.as_deref().unwrap_or(&shared_images));
        }
    }
    // Every attached image, each once, so one lookup checks them all.
    let images: Vec<uuid::Uuid> = attached
        .iter()
        .copied()
        .flatten()
        .copied()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let repeated = attached
        .iter()
        .any(|list| list.iter().collect::<BTreeSet<_>>().len() != list.len());
    let image_list = images.iter().map(uuid::Uuid::to_string).collect::<Vec<_>>().join(",");
    let requested_due = input.due;
    let requested_zone = input.zone.unwrap_or_else(|| String::from("UTC"));
    let failure_slot: Arc<Mutex<Option<BatchFailure>>> = Arc::new(Mutex::new(None));
    let failure_for_tx = failure_slot.clone();

    let result = db::transaction(async move |tx| {
        let base_author = Author {
            workspace,
            user,
            threads: false,
        };
        let access = access::authorize(tx, base_author, post_action(&action)).await?;
        let mut errors = BTreeMap::new();
        let mut has_validation = false;
        let mut has_conflict = false;

        let zone_valid = tx
            .query("SELECT name FROM pg_timezone_names WHERE name=$1")
            .bind(&requested_zone)
            .select_one()
            .await?;
        if zone_valid.is_none() {
            has_validation = true;
            push_error(&mut errors, "zone", "Choose a recognized IANA time zone.");
        }

        let new_post_row = Row {
            author: user,
            visibility: Visibility::Workspace,
        };
        if repeated {
            has_validation = true;
            push_error(&mut errors, "media_ids", "Each image can be attached only once.");
        } else if !images.is_empty() {
            let found = tx
                .query("SELECT created_by,visibility FROM media_files WHERE workspace_id=$1 AND id=ANY(string_to_array($2,',')::uuid[]) FOR SHARE")
                .bind(workspace)
                .bind(&image_list)
                .select()
                .await?;
            if found.len() != images.len() {
                has_validation = true;
                push_error(&mut errors, "media_ids", "The selected image is no longer available.");
            }
            for found in found {
                let image = Row::stored(found.try_get("created_by")?, &found.try_get::<String>("visibility")?);
                access.row(Action::ReadMedia, image)?;
                if new_post_row.visibility != image.visibility {
                    has_validation = true;
                    push_error(
                        &mut errors,
                        "media_ids",
                        "Attached image visibility must match the post visibility.",
                    );
                }
            }
        }

        let sending = matches!(action.as_str(), "publish" | "schedule" | "queue");
        let state = transition("draft", &action).ok_or_else(|| laravel::abort(409))?;
        let current = now();
        let mut prepared = Vec::with_capacity(channels.len());

        for channel in channels {
            let threads = channel.network == "threads";
            let ch_author = Author {
                workspace,
                user,
                threads,
            };
            let net = ch_author.network();
            let cap = capability(threads);
            let max_media = if sending { cap.max_media } else { MAX_DRAFT_MEDIA };
            let (body, images, thread_items) = if let Some(raw_items) = channel.thread_items.as_ref() {
                if !threads && raw_items.len() > 1 {
                    has_validation = true;
                    push_error(&mut errors, net, "Multi-post threads are only supported on Threads.");
                }
                if raw_items.is_empty() {
                    has_validation = true;
                    push_error(&mut errors, net, "Enter post text before continuing.");
                } else if raw_items.len() > cap.max_thread_items {
                    has_validation = true;
                    push_error(
                        &mut errors,
                        net,
                        format!("Threads supports at most {} posts per thread.", cap.max_thread_items),
                    );
                }
                let mut normalized = Vec::with_capacity(raw_items.len());
                for (idx, item) in raw_items.iter().enumerate() {
                    let item_body = item.body.trim().to_owned();
                    if item_body.is_empty() {
                        has_validation = true;
                        push_error(&mut errors, net, format!("Post {} cannot be empty.", idx + 1));
                    } else if sending && !cap.accepts_text(&item_body) {
                        has_validation = true;
                        push_error(
                            &mut errors,
                            net,
                            format!(
                                "Post {} exceeds the {}-character limit.",
                                idx + 1,
                                cap.max_characters
                            ),
                        );
                    } else if !sending && !accepts_draft_text(&item_body) {
                        has_validation = true;
                        push_error(
                            &mut errors,
                            net,
                            format!(
                                "Post {} exceeds the {MAX_DRAFT_CHARACTERS}-character draft limit.",
                                idx + 1
                            ),
                        );
                    }
                    let item_media = item.media_ids.as_deref().unwrap_or_default();
                    if item_media.len() > max_media {
                        has_validation = true;
                        push_error(
                            &mut errors,
                            net,
                            format!("Post {} can attach at most {} images.", idx + 1, max_media),
                        );
                    }
                    normalized.push((item_body, item_media.to_vec()));
                }
                let (root_body, root_images) = normalized.first().cloned().unwrap_or_default();
                (root_body, root_images, normalized)
            } else {
                let images = channel.media_ids.clone().unwrap_or_else(|| shared_images.clone());
                if images.len() > max_media {
                    has_validation = true;
                    push_error(&mut errors, net, format!("Attach at most {} images.", max_media));
                }
                let body = channel
                    .body
                    .as_deref()
                    .or(shared_body.as_deref())
                    .unwrap_or("")
                    .trim()
                    .to_owned();
                if body.is_empty() {
                    has_validation = true;
                    push_error(&mut errors, net, "Enter post text before continuing.");
                } else if sending && !cap.accepts_text(&body) {
                    has_validation = true;
                    push_error(
                        &mut errors,
                        net,
                        format!("Text exceeds the {}-character limit.", cap.max_characters),
                    );
                } else if !sending && !accepts_draft_text(&body) {
                    has_validation = true;
                    push_error(
                        &mut errors,
                        net,
                        format!("Text exceeds the {MAX_DRAFT_CHARACTERS}-character draft limit."),
                    );
                }
                (body, images, Vec::new())
            };

            let mut due = match state {
                "scheduled" if action == "schedule" => match requested_due.filter(|d| *d > current && *d < 253402300800) {
                    Some(ts) => Some(ts),
                    None => {
                        has_validation = true;
                        push_error(&mut errors, net, "Choose an unambiguous future time.");
                        None
                    }
                },
                "queued" => Some(current),
                _ => None,
            };
            let mut ch_zone = requested_zone.clone();

            let (target, account) = if sending {
                let target = infrastructure::delivery_target(threads);
                let target_ok = target.is_some() && channel.expected_delivery_target.as_deref() == target;
                if !target_ok {
                    has_conflict = true;
                    push_error(
                        &mut errors,
                        net,
                        "Delivery target changed or provider configuration is incomplete. Refresh before retrying.",
                    );
                }
                if action != "queue" && channel.driver.as_deref() != Some(driver(threads)) {
                    has_conflict = true;
                    push_error(&mut errors, net, "Channel driver changed. Refresh before retrying.");
                }
                let lock = if action == "queue" { Lock::Update } else { Lock::Share };
                let account = accounts::resolve(tx, access, ch_author, channel.account, lock).await?;
                let resolved_account = match account {
                    None => {
                        has_conflict = true;
                        push_error(&mut errors, net, "Connect this channel before publishing or scheduling.");
                        None
                    }
                    Some(account) => {
                        if account.provider != net {
                            has_validation = true;
                            push_error(&mut errors, net, "Selected account does not match this channel.");
                            None
                        } else if let Some(target_val) = target
                            && !account.delivers(ch_author, target_val)
                        {
                            has_conflict = true;
                            push_error(
                                &mut errors,
                                net,
                                "Reconnect this channel for the current delivery target.",
                            );
                            None
                        } else if access.publish_through(new_post_row, account.grant).is_err() {
                            has_conflict = true;
                            push_error(&mut errors, net, "You are not allowed to publish through this account.");
                            None
                        } else if threads && thread_items.len() > 1 && !account.supports_replies() {
                            has_conflict = true;
                            push_error(
                                &mut errors,
                                net,
                                "Reconnect Threads to grant reply permissions before publishing or scheduling a multi-post thread.",
                            );
                            None
                        } else {
                            Some(account)
                        }
                    }
                };

                if action == "queue"
                    && let Some(ref held) = resolved_account
                {
                    let schedule = schedule::read(tx, held.schedule(workspace), true).await?;
                    let slots = schedule.upcoming_slots(current, QUEUE_HORIZON_DAYS);
                    if slots.is_empty() {
                        has_conflict = true;
                        push_error(
                            &mut errors,
                            net,
                            "Add to queue needs posting times. Set them in Preferences.",
                        );
                    } else {
                        let taken: Vec<i64> = Author::holds(tx, (held, workspace), &slots, None, user)
                            .await?
                            .into_iter()
                            .map(|hold| hold.at)
                            .collect();
                        match schedule.first_free_slot(current, &taken) {
                            Some(slot) => {
                                due = Some(slot);
                                ch_zone = schedule.time_zone;
                            }
                            None => {
                                has_validation = true;
                                push_error(&mut errors, net, "No free posting slot in the next 14 days.");
                            }
                        }
                    }
                }
                (target, resolved_account)
            } else {
                (None, None)
            };

            prepared.push(PreparedChannel {
                author: ch_author,
                request_key: derive_request_key(&base_key, net),
                body,
                due,
                zone: ch_zone,
                target,
                account,
                images,
                thread_items,
            });
        }

        if !errors.is_empty() {
            if let Ok(mut slot) = failure_for_tx.lock() {
                *slot = Some(BatchFailure {
                    conflict: !has_validation && has_conflict,
                    message: "One or more channels failed validation.",
                    errors,
                });
            }
            return Err(laravel::abort(422));
        }

        let mut created = Vec::with_capacity(prepared.len());
        for item in prepared {
            let net = item.author.network();
            let id: Option<uuid::Uuid> = tx
                .query(
                    "INSERT INTO posts(workspace_id,user_id,body,request_key,network,created_by,updated_by,visibility,media_id)
                     VALUES($1,$2,$3,$4,$5,$2,$2,'workspace',$6)
                     ON CONFLICT(workspace_id,user_id,request_key) DO NOTHING RETURNING id",
                )
                .bind(workspace)
                .bind(user)
                .bind(&item.body)
                .bind(&item.request_key)
                .bind(net)
                .bind(item.images.first().copied())
                .scalar()
                .await?;
            let Some(id) = id else {
                let mut dup_errors = BTreeMap::new();
                push_error(
                    &mut dup_errors,
                    net,
                    "This post was already submitted. Refresh before retrying.",
                );
                if let Ok(mut slot) = failure_for_tx.lock() {
                    *slot = Some(BatchFailure {
                        conflict: true,
                        message: "Duplicate request key.",
                        errors: dup_errors,
                    });
                }
                return Err(laravel::abort(409));
            };
            if !item.images.is_empty() {
                let post_images = item.images.iter().map(uuid::Uuid::to_string).collect::<Vec<_>>().join(",");
                tx.query(
                    "INSERT INTO post_media(post_id,workspace_id,media_id,position)
                     SELECT $1,$2,media::uuid,(position-1)::smallint FROM unnest(string_to_array($3,',')) WITH ORDINALITY AS i(media,position)",
                )
                .bind(id)
                .bind(workspace)
                .bind(&post_images)
                .statement()
                .await?;
            }
            if item.author.threads && item.thread_items.len() > 1 {
                for (index, (item_body, item_media)) in item.thread_items.iter().enumerate() {
                    tx.query(
                        "INSERT INTO post_thread_items(post_id,workspace_id,position,body,state)
                         VALUES($1,$2,$3,$4,'pending')",
                    )
                    .bind(id)
                    .bind(workspace)
                    .bind(index as i16)
                    .bind(item_body)
                    .statement()
                    .await?;
                    if !item_media.is_empty() {
                        let media_list = item_media.iter().map(uuid::Uuid::to_string).collect::<Vec<_>>().join(",");
                        tx.query(
                            "INSERT INTO post_thread_item_media(post_id,item_position,workspace_id,media_id,position)
                             SELECT $1,$2,$3,media::uuid,(position-1)::smallint
                             FROM unnest(string_to_array($4,',')) WITH ORDINALITY AS i(media,position)",
                        )
                        .bind(id)
                        .bind(index as i16)
                        .bind(workspace)
                        .bind(&media_list)
                        .statement()
                        .await?;
                    }
                }
            }
            let publisher = item.account.as_ref().map(|_| user);
            let (account_id, subject) = item
                .account
                .as_ref()
                .map(|account| (account.id, account.subject.clone()))
                .unzip();
            tx.query(
                "INSERT INTO publications(post_id,state,due_at,zone,subject,driver,delivery_target,account_id,scheduled_by)
                 VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9)",
            )
            .bind(id)
            .bind(state)
            .bind(item.due)
            .bind(&item.zone)
            .bind(subject)
            .bind(driver(item.author.threads))
            .bind(item.target.unwrap_or("live"))
            .bind(account_id)
            .bind(publisher)
            .statement()
            .await?;
            let event = Changed {
                workspace_id: workspace,
                post_id: id,
                action: format!("post_{state}"),
            };
            outbox::enqueue(tx, &event).await?;
            created.push(CreatedPost { network: net, id });
        }
        Ok(created)
    })
    .await;

    match result {
        Ok(created) => Ok(Ok(created)),
        Err(err) => {
            if let Ok(mut slot) = failure_slot.lock()
                && let Some(failure) = slot.take()
            {
                return Ok(Err(failure));
            }
            Err(err)
        }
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
    access::authorize_read(tx, actor).await?;

    let drafts = tx
        .query(
            "SELECT p.id,p.body,p.network,d.due_at,d.zone
             FROM posts p JOIN publications d ON d.post_id=p.id
             WHERE p.workspace_id=$1 AND (p.visibility='workspace' OR p.created_by=$2) AND d.state='draft'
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
