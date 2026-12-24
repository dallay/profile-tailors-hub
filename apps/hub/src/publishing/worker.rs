use super::{
    access::{self, Action},
    accounts,
    application::Author,
    domain::{Changed, Outcome, accepted_state},
    infrastructure::{deliver, delivery_target, driver},
    now,
};
use crate::outbox;
use laravel::{
    db,
    queue::{Queueable, job},
};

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
        // A post never changes workspace, author or network, so this unlocked read is safe. The
        // permission check then locks the workspace and membership before the post, the same
        // order every request takes.
        let Some(post) = tx
            .query("SELECT workspace_id,user_id,network FROM posts WHERE id=$1")
            .bind(id)
            .select_one()
            .await?
        else {
            return Ok(None);
        };
        let sender = Author {
            workspace: post.try_get("workspace_id")?,
            user: post.try_get("user_id")?,
            threads: post.try_get::<String>("network")? == "threads",
        };
        if access::lookup(tx, sender, Action::Deliver).await?.is_none() {
            return Ok(None);
        }
        let Some(row) = tx
            .query(
                "SELECT p.workspace_id,p.user_id,p.network,p.media_id,p.body,d.subject,d.driver,d.delivery_target,c.delivery_target AS connection_target,c.credential,c.id AS account_id
            FROM publications d JOIN posts p ON p.id=d.post_id
            LEFT JOIN social_accounts c ON c.connected_by=p.user_id AND c.workspace_id=p.workspace_id
                AND c.visibility='private' AND c.provider=p.network AND c.driver=d.driver
                AND c.provider_account_id=d.subject AND c.expires_at>$2
            WHERE p.id=$1 AND d.state IN ('queued','scheduled') AND d.due_at<=$2
            FOR UPDATE OF p,d",
            )
            .bind(id)
            .bind(now())
            .select_one()
            .await?
        else {
            return Ok(None);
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
        Ok(Some((row, attempt)))
    })
    .await?;
    let Some((row, attempt)) = claim else { return Ok(()) };
    let workspace_id = row.try_get("workspace_id")?;
    let author = Author {
        workspace: workspace_id,
        user: row.try_get("user_id")?,
        threads: row.try_get::<String>("network")? == "threads",
    };
    let target: String = row.try_get("delivery_target")?;
    let connection_target: Option<String> = row.try_get("connection_target")?;
    let outcome = if delivery_target(author.threads) != Some(target.as_str()) {
        Outcome::Failed("target_changed")
    } else if connection_target.as_deref() != Some(target.as_str()) {
        Outcome::Failed("reconnect")
    } else {
        match row.try_get::<Option<String>>("credential")? {
            Some(credential) if row.try_get::<String>("driver")? == driver(author.threads) => {
                let outcome = deliver(
                    id,
                    &row.try_get::<String>("subject")?,
                    &row.try_get::<String>("body")?,
                    &credential,
                    author,
                    row.try_get("media_id")?,
                )
                .await;
                if matches!(outcome, Outcome::Failed("reconnect")) {
                    accounts::needs_reconnect(row.try_get("account_id")?, credential).await?;
                }
                outcome
            }
            _ => Outcome::Failed("reconnect"),
        }
    };
    record(id, author, attempt, &target, outcome).await
}

/// Stores what the provider answered for the claimed `attempt`. A throttled request goes back on
/// the schedule only while its author may still deliver; otherwise it is cancelled, so a removal
/// that committed during the request is not undone by the retry.
pub(super) async fn record(
    id: uuid::Uuid,
    author: Author,
    attempt: i32,
    target: &str,
    outcome: Outcome,
) -> laravel::Result<()> {
    let workspace_id = author.workspace;
    let (state, external, error) = match outcome {
        Outcome::Accepted(reference) => (accepted_state(target), Some(reference), None),
        Outcome::Failed(code) => ("failed", None, Some(code)),
        Outcome::Throttled if attempt < 3 => ("scheduled", None, Some("rate_limit")),
        Outcome::Throttled => ("failed", None, Some("rate_limit")),
        Outcome::Uncertain => ("uncertain", None, Some("check_provider")),
    };
    db::transaction(async move |tx| {
        let (state, error) = if state == "scheduled" {
            match access::may_retry(tx, author).await? {
                Ok(()) => (state, error),
                Err(code) => ("cancelled", Some(code)),
            }
        } else {
            (state, error)
        };
        let updated = tx
            .query(
                "UPDATE publications SET state=$1,external_id=$2,error=$3,
            due_at=CASE WHEN $1='scheduled' THEN $4 ELSE due_at END
            WHERE post_id=$5 AND state='publishing' AND attempts=$6 RETURNING post_id",
            )
            .bind(state)
            .bind(external)
            .bind(error)
            .bind(now() + 60 * i64::from(attempt))
            .bind(id)
            .bind(attempt)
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
