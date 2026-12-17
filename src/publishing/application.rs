use super::{
    domain::{Changed, transition},
    infrastructure::driver,
    now,
};
use crate::outbox;
use laravel::db::{self, FromRow, Transaction};
use serde::Serialize;

#[derive(Clone, Copy, Serialize, serde::Deserialize)]
pub(crate) struct Author {
    pub workspace: u64,
    pub user: u64,
    pub threads: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct Edit {
    pub action: String,
    pub id: Option<u64>,
    revision: Option<i64>,
    request_key: Option<String>,
    driver: Option<String>,
    body: Option<String>,
    media_id: Option<u64>,
    due: Option<i64>,
    zone: Option<String>,
}

#[derive(Serialize, FromRow)]
pub(crate) struct Entry {
    id: u64,
    revision: i64,
    body: String,
    media_id: Option<u64>,
    idea: bool,
    state: String,
    due_at: Option<i64>,
    zone: Option<String>,
    external_id: Option<String>,
    error: Option<String>,
    driver: Option<String>,
}

impl Author {
    pub fn network(self) -> &'static str {
        if self.threads { "threads" } else { "linkedin" }
    }
    pub(crate) async fn check(self, tx: &mut Transaction<'_>) -> laravel::Result<()> {
        tx.query(
            "SELECT w.id FROM workspaces w JOIN workspace_memberships m ON m.workspace_id=w.id
             WHERE w.id=$1 AND m.user_id=$2 AND w.archived_at IS NULL FOR UPDATE OF w,m",
        )
        .bind(self.workspace)
        .bind(self.user)
        .select_one()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
        Ok(())
    }

    pub async fn read(self) -> laravel::Result<(Vec<Entry>, bool)> {
        db::transaction(async move |tx| {
            self.check(tx).await?;
            let connected = self.subject(tx).await?.is_some();
            let entries = tx
                .query(
                    "SELECT p.id,p.revision,p.body,p.media_id,p.idea,d.state,d.due_at,d.zone,d.external_id,d.error,d.driver
             FROM posts p JOIN publications d ON d.post_id=p.id WHERE p.workspace_id=$1 AND p.user_id=$2 AND p.network=$3
             ORDER BY p.id DESC",
                )
                .bind(self.workspace)
                .bind(self.user)
                .bind(self.network()).select_as::<Entry>()
                .await?;
            Ok((entries, connected))
        })
        .await
    }

    async fn subject(self, tx: &mut Transaction<'_>) -> laravel::Result<Option<String>> {
        let subject = tx
            .query(
                "SELECT subject FROM social_connections
             WHERE workspace_id=$1 AND user_id=$2 AND driver=$3 AND expires_at>$4 AND network=$5",
            )
            .bind(self.workspace)
            .bind(self.user)
            .bind(driver(self.threads))
            .bind(now())
            .bind(self.network())
            .scalar()
            .await?;
        Ok(subject)
    }

    pub async fn connect(self, profile: Option<(String, String, i64)>) -> laravel::Result<()> {
        db::transaction(async move |tx| {
            self.check(tx).await?;
            if let Some((subject, token, expires)) = profile {
                let encrypted = laravel::crypt::encrypt_string(&token)?;
                tx.query(
                    "INSERT INTO social_connections(workspace_id,user_id,driver,subject,credential,expires_at,network)
                     VALUES ($1,$2,$3,$4,$5,$6,$7) ON CONFLICT(workspace_id,user_id,network) DO UPDATE SET
                     driver=excluded.driver,subject=excluded.subject,credential=excluded.credential,
                     expires_at=excluded.expires_at",
                )
                .bind(self.workspace)
                .bind(self.user)
                .bind(driver(self.threads))
                .bind(subject)
                .bind(encrypted)
                .bind(expires)
                .bind(self.network())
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

    async fn lock_or_create(self, tx: &mut Transaction<'_>, input: &Edit) -> laravel::Result<(u64, String)> {
        if let Some(id) = input.id {
            let row = tx
                .query(
                    "SELECT p.revision,d.state FROM posts p JOIN publications d ON d.post_id=p.id
                 WHERE p.id=$1 AND p.workspace_id=$2 AND p.user_id=$3 AND p.network=$4 FOR UPDATE",
                )
                .bind(id)
                .bind(self.workspace)
                .bind(self.user)
                .bind(self.network())
                .select_one()
                .await?
                .ok_or_else(|| laravel::abort(404))?;
            let revision: i64 = row.try_get("revision")?;
            if input.revision != Some(revision) {
                return Err(laravel::abort(409));
            }
            return Ok((id, row.try_get("state")?));
        }
        let key = input
            .request_key
            .as_deref()
            .filter(|s| (1..=64).contains(&s.len()))
            .ok_or_else(|| laravel::abort(422))?;
        let id: u64 = tx
            .query(
                "INSERT INTO posts(workspace_id,user_id,body,request_key,network) VALUES($1,$2,'',$3,$4)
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
        Ok((id, String::from("draft")))
    }

    async fn write(self, tx: &mut Transaction<'_>, id: u64, input: &Edit, state: &str) -> laravel::Result<()> {
        let body = input.body.as_deref().unwrap_or("").trim();
        if body.is_empty() || body.chars().count() > if self.threads { 500 } else { 3000 } {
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
        let subject = if due.is_some() {
            if input.driver.as_deref() != Some(driver(self.threads)) {
                return Err(laravel::abort(409));
            }
            Some(self.subject(tx).await?.ok_or_else(|| laravel::abort(409))?)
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
            tx.query("SELECT id FROM media_files WHERE id=$1 AND workspace_id=$2 AND user_id=$3")
                .bind(file)
                .bind(self.workspace)
                .bind(self.user)
                .select_one()
                .await?
                .ok_or_else(|| laravel::abort(404))?;
        }
        tx.query("UPDATE posts SET body=$1,revision=revision+1,media_id=$3,idea=$4 WHERE id=$2")
            .bind(body)
            .bind(id)
            .bind(input.media_id)
            .bind(input.action == "idea")
            .statement()
            .await?;
        tx.query("UPDATE publications SET state=$1,due_at=$2,zone=$3,subject=$4,driver=$5,error=NULL WHERE post_id=$6")
            .bind(state)
            .bind(due)
            .bind(zone)
            .bind(subject)
            .bind(driver(self.threads))
            .bind(id)
            .statement()
            .await?;
        Ok(())
    }

    pub async fn edit(self, input: Edit) -> laravel::Result<u64> {
        db::transaction(async move |tx| {
            self.check(tx).await?;
            if input.id.is_none() && !matches!(input.action.as_str(), "idea" | "save" | "publish" | "schedule") {
                return Err(laravel::abort(422));
            }
            let (id, previous) = self.lock_or_create(tx, &input).await?;
            let state = transition(&previous, &input.action).ok_or_else(|| laravel::abort(409))?;
            match state {
                "deleted" => {
                    tx.query("DELETE FROM posts WHERE id=$1").bind(id).statement().await?;
                }
                "cancelled" => {
                    tx.query("UPDATE publications SET state='cancelled' WHERE post_id=$1")
                        .bind(id)
                        .statement()
                        .await?;
                    tx.query("UPDATE posts SET revision=revision+1 WHERE id=$1")
                        .bind(id)
                        .statement()
                        .await?;
                }
                _ => self.write(tx, id, &input, state).await?,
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
