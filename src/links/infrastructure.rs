use std::future::Future;

use laravel::db::{self, FromRow, Transaction};

use super::{
    application::{Link, LinkStore, RedirectStore},
    domain::{LinkChange, LinkError},
};

pub struct PostgresLinkStore;

#[derive(FromRow)]
struct LinkRow {
    id: u64,
    slug: String,
    destination: String,
    archived: bool,
    expires_at: Option<i64>,
    clicks: i64,
    revision: i64,
    created_at: i64,
}

impl From<LinkRow> for Link {
    fn from(row: LinkRow) -> Self {
        Self {
            id: row.id,
            slug: row.slug,
            destination: row.destination,
            archived: row.archived,
            expires_at: row.expires_at,
            clicks: row.clicks,
            revision: row.revision,
            created_at: row.created_at,
        }
    }
}

async fn authorize(tx: &mut Transaction<'_>, workspace: u64, user: u64) -> laravel::Result<()> {
    tx.query(
        "SELECT w.id FROM workspaces w JOIN workspace_memberships m ON m.workspace_id=w.id
        WHERE w.id=$1 AND m.user_id=$2 AND w.archived_at IS NULL FOR UPDATE OF w,m",
    )
    .bind(workspace)
    .bind(user)
    .select_one()
    .await?
    .ok_or_else(|| laravel::abort(404))?;
    Ok(())
}

impl LinkStore for PostgresLinkStore {
    type Error = laravel::Error;

    fn list(&self, workspace: u64, user: u64) -> impl Future<Output = laravel::Result<Vec<Link>>> + Send {
        async move {
            let rows: Vec<LinkRow> = db::transaction(async move |tx| {
                authorize(tx, workspace, user).await?;
                tx.query("SELECT id,slug,destination,archived,expires_at,clicks,revision,created_at FROM short_links WHERE workspace_id=$1 ORDER BY id DESC LIMIT 200")
                    .bind(workspace).select_as().await
            })
            .await?;

            Ok(rows.into_iter().map(Link::from).collect())
        }
    }

    fn save<F>(
        &self,
        workspace: u64,
        user: u64,
        id: Option<u64>,
        decide: F,
    ) -> impl Future<Output = Result<Result<(), LinkError>, Self::Error>> + Send
    where
        F: FnOnce(Option<i64>) -> Result<LinkChange, LinkError> + Send,
    {
        async move {
            db::transaction(async move |tx| {
                authorize(tx, workspace, user).await?;
                let revision = if let Some(id) = id {
                    let Some(row) = tx
                        .query("SELECT revision FROM short_links WHERE id=$1 AND workspace_id=$2 FOR UPDATE")
                        .bind(id)
                        .bind(workspace)
                        .select_one()
                        .await?
                    else {
                        return Ok(Err(LinkError::NotFound));
                    };
                    Some(row.try_get("revision")?)
                } else {
                    None
                };

                let change = match decide(revision) {
                    Ok(change) => change,
                    Err(error) => return Ok(Err(error)),
                };

                match change {
                    LinkChange::Create {
                        slug,
                        destination,
                        expires_at,
                        created_at,
                    } => {
                        let inserted = tx
                            .query("INSERT INTO short_links(workspace_id,slug,destination,expires_at,created_at) VALUES($1,$2,$3,$4,$5) ON CONFLICT(slug) DO NOTHING RETURNING id")
                            .bind(workspace)
                            .bind(slug)
                            .bind(destination)
                            .bind(expires_at)
                            .bind(created_at)
                            .select_one()
                            .await?;
                        if inserted.is_none() {
                            return Ok(Err(LinkError::Conflict));
                        }
                    }
                    LinkChange::Update {
                        id,
                        destination,
                        expires_at,
                    } => {
                        tx.query("UPDATE short_links SET destination=$1,expires_at=$2,revision=revision+1 WHERE id=$3")
                            .bind(destination)
                            .bind(expires_at)
                            .bind(id)
                            .statement()
                            .await?;
                    }
                    LinkChange::SetArchived { id, archived } => {
                        tx.query("UPDATE short_links SET archived=$1,revision=revision+1 WHERE id=$2")
                            .bind(archived)
                            .bind(id)
                            .statement()
                            .await?;
                    }
                }

                Ok(Ok(()))
            })
            .await
        }
    }
}

impl RedirectStore for PostgresLinkStore {
    type Error = laravel::Error;

    fn resolve<'a>(
        &'a self,
        slug: &'a str,
        now: i64,
    ) -> impl Future<Output = laravel::Result<Option<String>>> + Send + 'a {
        async move {
            db::transaction(async move |tx| {
                tx.query(
                    "UPDATE short_links SET clicks=clicks+1 WHERE slug=$1 AND NOT archived
                    AND (expires_at IS NULL OR expires_at>$2) AND EXISTS
                    (SELECT 1 FROM workspaces WHERE id=workspace_id AND archived_at IS NULL)
                    RETURNING destination",
                )
                .bind(slug)
                .bind(now)
                .scalar()
                .await
            })
            .await
        }
    }
}
