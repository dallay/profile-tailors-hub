use super::{
    access::{self, Action, Delivery, Row},
    accounts,
    application::Author,
    domain::{Changed, Outcome, accepted_state},
    infrastructure::{deliver, deliver_thread_item, delivery_target, driver},
    now,
};
use crate::outbox;
use laravel::{
    db::{self, FromRow},
    queue::{Queueable, job},
};

#[derive(FromRow)]
struct ClaimedThreadItem {
    position: i16,
    body: String,
    state: String,
    external_id: Option<String>,
    media_ids: Option<String>,
}

#[derive(Queueable)]
pub struct Publish {
    pub id: uuid::Uuid,
}

#[job]
impl Publish {
    pub async fn handle(self) -> laravel::Result<()> {
        process(self.id).await
    }
}

pub async fn dispatch_due() -> laravel::Result<()> {
    let ids = db::transaction(async |tx| {
        // A stopped worker may have submitted the request already.
        tx.query(
            "WITH stale AS (UPDATE publications SET state='uncertain',error='check_provider'
            WHERE state='publishing' AND claimed_at<$1 RETURNING post_id,attempts)
            UPDATE publication_attempts a SET outcome='uncertain' FROM stale s
            WHERE s.post_id=a.post_id AND s.attempts=a.number",
        )
        .bind(now() - 300)
        .statement()
        .await?;
        tx.query(
            "SELECT post_id FROM publications WHERE state IN ('scheduled','queued') AND due_at<=$1
            ORDER BY due_at,post_id LIMIT 100",
        )
        .bind(now())
        .select()
        .await
    })
    .await?;
    for row in ids {
        Publish {
            id: row.try_get("post_id")?,
        }
        .dispatch()
        .await?;
    }
    Ok(())
}

pub async fn process(id: uuid::Uuid) -> laravel::Result<()> {
    // Only the transaction winning this conditional claim may call the provider.
    let claim = db::transaction(async move |tx| {
        // A post never changes workspace, author or network, so this unlocked read only picks
        // whose permission to lock. Who scheduled it and through which account are checked again
        // once the post is locked. Posts queued by code from before accounts carry no account:
        // they go out through their author's private account with the identity they were queued for.
        let Some(post) = tx
            .query(
                "SELECT p.workspace_id,p.user_id,p.network,COALESCE(d.scheduled_by,p.user_id) AS publisher,
                    COALESCE(d.account_id,(SELECT a.id FROM social_accounts a WHERE a.workspace_id=p.workspace_id
                        AND a.connected_by=p.user_id AND a.provider=p.network AND a.visibility='private'
                        AND a.provider_account_id=d.subject)) AS account_id
                 FROM posts p JOIN publications d ON d.post_id=p.id WHERE p.id=$1",
            )
            .bind(id)
            .select_one()
            .await?
        else {
            return Ok(None);
        };
        let workspace: uuid::Uuid = post.try_get("workspace_id")?;
        let publisher = Author {
            workspace,
            user: post.try_get("publisher")?,
            threads: post.try_get::<String>("network")? == "threads",
        };
        let account: Option<uuid::Uuid> = post.try_get("account_id")?;
        // Workspace and membership first, then the account, then the post: the order every
        // request takes, so a disconnect or a change of the switch waits for this claim.
        let Some(access) = access::lookup(tx, publisher, Action::Deliver).await? else {
            return refuse(tx, id, (publisher.user, account), "access_revoked").await;
        };
        let grant = match account {
            Some(account) => accounts::grant(tx, workspace, account, None).await?,
            None => None,
        };
        let Some(row) = tx
            .query(
                "SELECT p.workspace_id,p.network,(SELECT string_agg(i.media_id::text,',' ORDER BY i.position) FROM post_media i WHERE i.post_id=p.id) AS media_ids,p.body,p.created_by,p.visibility,d.subject,d.driver,d.delivery_target,
                    c.delivery_target AS connection_target,c.credential,c.id AS account_id,c.scopes AS connection_scopes
            FROM publications d JOIN posts p ON p.id=d.post_id
            LEFT JOIN social_accounts c ON c.id=$3 AND c.workspace_id=p.workspace_id
                AND c.provider=p.network AND c.driver=d.driver
                AND c.provider_account_id=d.subject AND c.expires_at>$2
            WHERE p.id=$1 AND d.state IN ('queued','scheduled') AND d.due_at<=$2
                AND COALESCE(d.scheduled_by,p.user_id)=$4
                AND (d.account_id IS NULL OR d.account_id IS NOT DISTINCT FROM $3)
            FOR UPDATE OF p,d",
            )
            .bind(id)
            .bind(now())
            .bind(account)
            .bind(publisher.user)
            .select_one()
            .await?
        else {
            return Ok(None);
        };
        // An account that is gone or lost its identity fails below as a reconnect, after an
        // attempt, as before. A publisher who may no longer use it never reaches the provider.
        if let Some(grant) = grant {
            let post = Row::stored(row.try_get("created_by")?, &row.try_get::<String>("visibility")?);
            if access.publish_through(post, grant).is_err() {
                return refuse(tx, id, (publisher.user, account), "access_revoked").await;
            }
        }
        let thread_items = if publisher.threads {
            tx.query(
                "SELECT i.position,i.body,i.state,i.external_id,
                    (SELECT string_agg(m.media_id::text,',' ORDER BY m.position)
                     FROM post_thread_item_media m
                     WHERE m.post_id=i.post_id AND m.item_position=i.position) AS media_ids
                 FROM post_thread_items i WHERE i.post_id=$1 ORDER BY i.position",
            )
            .bind(id)
            .select_as::<ClaimedThreadItem>()
            .await?
        } else {
            Vec::new()
        };
        let attempt: i32 = tx
            .query(
                "UPDATE publications SET state='publishing',attempts=attempts+1,claimed_at=$1
            WHERE post_id=$2 RETURNING attempts",
            )
            .bind(now())
            .bind(id)
            .scalar()
            .await?
            .ok_or_else(|| laravel::abort(500))?;
        tx.query("INSERT INTO publication_attempts(post_id,number,started_at,outcome) VALUES($1,$2,$3,'publishing')")
            .bind(id)
            .bind(attempt)
            .bind(now())
            .statement()
            .await?;
        Ok(Some((row, attempt, publisher, thread_items)))
    })
    .await?;
    let Some((row, attempt, publisher, thread_items)) = claim else {
        return Ok(());
    };
    let target: String = row.try_get("delivery_target")?;
    let connection_target: Option<String> = row.try_get("connection_target")?;
    let connection_scopes: Option<String> = row.try_get("connection_scopes")?;
    let account: Option<uuid::Uuid> = row.try_get("account_id")?;
    let subject: String = row.try_get::<Option<String>>("subject")?.unwrap_or_default();
    let delivery = account.map(|account| Delivery {
        publisher,
        post: id,
        account,
        subject: subject.clone(),
    });
    let outcome = if delivery_target(publisher.threads) != Some(target.as_str()) {
        Outcome::Failed("target_changed")
    } else if connection_target.as_deref() != Some(target.as_str()) {
        Outcome::Failed("reconnect")
    } else {
        match (row.try_get::<Option<String>>("credential")?, &delivery) {
            (Some(credential), Some(delivery)) if row.try_get::<String>("driver")? == driver(publisher.threads) => {
                if publisher.threads && thread_items.len() > 1 {
                    deliver_thread_chain(
                        id,
                        attempt,
                        &target,
                        &credential,
                        connection_scopes.as_deref(),
                        delivery.clone(),
                        thread_items,
                    )
                    .await?
                } else {
                    let outcome = deliver(
                        &row.try_get::<String>("body")?,
                        &credential,
                        delivery.clone(),
                        crate::media::ids(row.try_get("media_ids")?),
                    )
                    .await;
                    if matches!(outcome, Outcome::Failed("reconnect")) {
                        accounts::needs_reconnect(delivery.account, credential).await?;
                    }
                    outcome
                }
            }
            _ => Outcome::Failed("reconnect"),
        }
    };
    record(id, publisher, delivery, attempt, &target, outcome).await
}

async fn deliver_thread_chain(
    post_id: uuid::Uuid,
    attempt: i32,
    target: &str,
    credential: &str,
    scopes: Option<&str>,
    delivery: Delivery,
    items: Vec<ClaimedThreadItem>,
) -> laravel::Result<Outcome> {
    if !accounts::supports_replies("threads", driver(true), scopes) {
        accounts::needs_reconnect(delivery.account, credential.to_owned()).await?;
        return Ok(Outcome::Failed("reconnect"));
    }
    let accepted = accepted_state(target);
    let mut root_external_id: Option<String> = None;
    let mut last_external_id: Option<String> = None;

    for item in items {
        if item.state == accepted
            && let Some(ext_id) = item.external_id
        {
            if item.position == 0 {
                root_external_id = Some(ext_id.clone());
            }
            last_external_id = Some(ext_id);
            continue;
        }
        if let Err(code) = access::recheck_delivery(delivery.clone()).await {
            checkpoint_item_failure(post_id, item.position, "failed", code).await?;
            return Ok(Outcome::Failed(code));
        }
        let outcome = deliver_thread_item(
            &item.body,
            credential,
            delivery.clone(),
            crate::media::ids(item.media_ids),
            last_external_id.as_deref(),
            item.position,
        )
        .await;
        match outcome {
            Outcome::Accepted(ext_id) => {
                checkpoint_item_accepted(post_id, attempt, item.position, accepted, &ext_id).await?;
                if item.position == 0 {
                    root_external_id = Some(ext_id.clone());
                }
                last_external_id = Some(ext_id);
            }
            Outcome::Throttled => {
                checkpoint_item_error(post_id, item.position, "rate_limit").await?;
                return Ok(Outcome::Throttled);
            }
            Outcome::Failed(code) => {
                if code == "reconnect" {
                    accounts::needs_reconnect(delivery.account, credential.to_owned()).await?;
                }
                checkpoint_item_failure(post_id, item.position, "failed", code).await?;
                return Ok(Outcome::Failed(code));
            }
            Outcome::Uncertain => {
                checkpoint_item_failure(post_id, item.position, "uncertain", "check_provider").await?;
                return Ok(Outcome::Uncertain);
            }
        }
    }

    Ok(root_external_id
        .or(last_external_id)
        .map(Outcome::Accepted)
        .unwrap_or(Outcome::Uncertain))
}

async fn checkpoint_item_accepted(
    post_id: uuid::Uuid,
    attempt: i32,
    position: i16,
    state: &'static str,
    external_id: &str,
) -> laravel::Result<()> {
    let external_id = external_id.to_owned();
    db::transaction(async move |tx| {
        tx.query(
            "UPDATE post_thread_items SET state=$1,external_id=$2,error=NULL,published_at=$3
             WHERE post_id=$4 AND position=$5",
        )
        .bind(state)
        .bind(&external_id)
        .bind(now())
        .bind(post_id)
        .bind(position)
        .statement()
        .await?;
        if position == 0 {
            tx.query("UPDATE publications SET external_id=$1 WHERE post_id=$2 AND state='publishing' AND attempts=$3")
                .bind(&external_id)
                .bind(post_id)
                .bind(attempt)
                .statement()
                .await?;
        }
        Ok(())
    })
    .await
}

async fn checkpoint_item_error(post_id: uuid::Uuid, position: i16, error: &'static str) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        tx.query("UPDATE post_thread_items SET error=$1 WHERE post_id=$2 AND position=$3")
            .bind(error)
            .bind(post_id)
            .bind(position)
            .statement()
            .await?;
        Ok(())
    })
    .await
}

async fn checkpoint_item_failure(
    post_id: uuid::Uuid,
    position: i16,
    state: &'static str,
    error: &'static str,
) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        tx.query("UPDATE post_thread_items SET state=$1,error=$2 WHERE post_id=$3 AND position=$4")
            .bind(state)
            .bind(error)
            .bind(post_id)
            .bind(position)
            .statement()
            .await?;
        Ok(())
    })
    .await
}

/// Fails a due delivery whose publisher may no longer send it, without calling the provider. It
/// touches only the delivery the claim read, so a post rescheduled meanwhile by someone else, or
/// through another account, is left for its own claim.
async fn refuse<T>(
    tx: &mut db::Transaction<'_>,
    id: uuid::Uuid,
    (publisher, account): (uuid::Uuid, Option<uuid::Uuid>),
    code: &'static str,
) -> laravel::Result<Option<T>> {
    let refused = tx
        .query(
            "UPDATE publications d SET state='failed',error=$2 FROM posts p
              WHERE d.post_id=$1 AND p.id=d.post_id AND d.state IN ('queued','scheduled') AND d.due_at<=$3
                AND COALESCE(d.scheduled_by,p.user_id)=$4
                AND (d.account_id IS NULL OR d.account_id IS NOT DISTINCT FROM $5)
              RETURNING d.post_id",
        )
        .bind(id)
        .bind(code)
        .bind(now())
        .bind(publisher)
        .bind(account)
        .select_one()
        .await?;
    if refused.is_some() {
        let workspace_id = tx
            .query("SELECT workspace_id FROM posts WHERE id=$1")
            .bind(id)
            .scalar::<uuid::Uuid>()
            .await?
            .ok_or_else(|| laravel::abort(500))?;
        outbox::enqueue(
            tx,
            &Changed {
                workspace_id,
                post_id: id,
                action: String::from("post_failed"),
            },
        )
        .await?;
    }
    Ok(None)
}

/// Stores what the provider answered for the claimed `attempt`. A throttled request goes back on
/// the schedule only while its publisher may still send it through the same account; otherwise it
/// is cancelled, so a removal or revocation that committed during the request is not undone by the
/// retry. A retry keeps the account it was authorized through, also when the post was claimed
/// unbound and its account was shared meanwhile.
pub(super) async fn record(
    id: uuid::Uuid,
    author: Author,
    delivery: Option<Delivery>,
    attempt: i32,
    target: &str,
    outcome: Outcome,
) -> laravel::Result<()> {
    let workspace_id = author.workspace;
    let account = delivery.as_ref().map(|delivery| delivery.account);
    let (state, external, error) = match outcome {
        Outcome::Accepted(reference) => (accepted_state(target), Some(reference), None),
        Outcome::Failed(code) => ("failed", None, Some(code)),
        Outcome::Throttled if attempt < 3 => ("scheduled", None, Some("rate_limit")),
        Outcome::Throttled => ("failed", None, Some("rate_limit")),
        Outcome::Uncertain => ("uncertain", None, Some("check_provider")),
    };
    db::transaction(async move |tx| {
        let (state, error) = if state == "scheduled" {
            match access::may_retry(tx, author, delivery.as_ref()).await? {
                Ok(()) => (state, error),
                Err(code) => ("cancelled", Some(code)),
            }
        } else {
            (state, error)
        };
        let updated = tx
            .query(
                "UPDATE publications SET state=$1,external_id=COALESCE($2,external_id),error=$3,
            due_at=CASE WHEN $1='scheduled' THEN $4 ELSE due_at END,
            account_id=CASE WHEN $1='scheduled' THEN COALESCE(account_id,$7) ELSE account_id END
            WHERE post_id=$5 AND state='publishing' AND attempts=$6 RETURNING post_id",
            )
            .bind(state)
            .bind(external)
            .bind(error)
            .bind(now() + 60 * i64::from(attempt))
            .bind(id)
            .bind(attempt)
            .bind(account)
            .select_one()
            .await?;
        if updated.is_some() {
            tx.query("UPDATE publication_attempts SET outcome=$1 WHERE post_id=$2 AND number=$3")
                .bind(error.unwrap_or(state))
                .bind(id)
                .bind(attempt)
                .statement()
                .await?;
            outbox::enqueue(
                tx,
                &Changed {
                    workspace_id,
                    post_id: id,
                    action: format!("post_{state}"),
                },
            )
            .await?;
        }
        Ok(())
    })
    .await
}
