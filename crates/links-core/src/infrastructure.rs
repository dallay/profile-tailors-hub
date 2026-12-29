use laravel::db::{self, FromRow, Transaction};

use crate::{
    application::{HostRedirectStore, Link, LinkStore, RedirectStore},
    domain::{LinkChange, LinkError},
};

pub struct PostgresLinkStore;

#[derive(FromRow)]
struct LinkRow {
    id: uuid::Uuid,
    slug: String,
    destination: String,
    collection_id: Option<uuid::Uuid>,
    collection_name: Option<String>,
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
            collection_id: row.collection_id,
            collection_name: row.collection_name,
            archived: row.archived,
            expires_at: row.expires_at,
            clicks: row.clicks,
            revision: row.revision,
            created_at: row.created_at,
        }
    }
}

enum WorkspaceLock {
    Read,
    Write,
}

async fn authorize(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    lock: WorkspaceLock,
) -> laravel::Result<()> {
    tx.query(match lock {
        WorkspaceLock::Read => {
            "SELECT w.id FROM workspaces w JOIN workspace_memberships m ON m.workspace_id=w.id
        WHERE w.id=$1 AND m.user_id=$2 AND w.archived_at IS NULL FOR SHARE OF w,m"
        }
        WorkspaceLock::Write => {
            "SELECT w.id FROM workspaces w JOIN workspace_memberships m ON m.workspace_id=w.id
        WHERE w.id=$1 AND m.user_id=$2 AND w.archived_at IS NULL FOR UPDATE OF w,m"
        }
    })
    .bind(workspace)
    .bind(user)
    .select_one()
    .await?
    .ok_or_else(|| laravel::abort(404))?;
    Ok(())
}

impl LinkStore for PostgresLinkStore {
    type Error = laravel::Error;

    async fn list(&self, workspace: uuid::Uuid, user: uuid::Uuid) -> laravel::Result<Vec<Link>> {
        let rows: Vec<LinkRow> = db::transaction(async move |tx| {
            authorize(tx, workspace, user, WorkspaceLock::Read).await?;
            tx.query("SELECT l.id,l.slug,l.destination,l.collection_id,c.name AS collection_name,l.archived,l.expires_at,l.clicks,l.revision,l.created_at
                      FROM short_links l LEFT JOIN link_collections c ON c.id=l.collection_id AND c.workspace_id=l.workspace_id
                      WHERE l.workspace_id=$1 ORDER BY l.id DESC LIMIT 200")
                .bind(workspace).select_as().await
        })
        .await?;

        Ok(rows.into_iter().map(Link::from).collect())
    }

    async fn save<F>(
        &self,
        workspace: uuid::Uuid,
        user: uuid::Uuid,
        id: Option<uuid::Uuid>,
        decide: F,
    ) -> Result<Result<(), LinkError>, Self::Error>
    where
        F: FnOnce(Option<i64>) -> Result<LinkChange, LinkError> + Send,
    {
        db::transaction(async move |tx| {
            authorize(tx, workspace, user, WorkspaceLock::Write).await?;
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
                    collection_id,
                    created_at,
                } => {
                    if let Some(collection_id) = collection_id
                        && tx.query("SELECT id FROM link_collections WHERE id=$1 AND workspace_id=$2")
                            .bind(collection_id)
                            .bind(workspace)
                            .select_one()
                            .await?
                            .is_none()
                    {
                        return Ok(Err(LinkError::NotFound));
                    }
                    let inserted = tx
                        .query("INSERT INTO short_links(workspace_id,slug,destination,expires_at,created_at,collection_id) VALUES($1,$2,$3,$4,$5,$6) ON CONFLICT(slug) DO NOTHING RETURNING id")
                        .bind(workspace)
                        .bind(slug)
                        .bind(destination)
                        .bind(expires_at)
                        .bind(created_at)
                        .bind(collection_id)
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
                    collection_id,
                } => {
                    if let Some(collection_id) = collection_id
                        && tx.query("SELECT id FROM link_collections WHERE id=$1 AND workspace_id=$2")
                            .bind(collection_id)
                            .bind(workspace)
                            .select_one()
                            .await?
                            .is_none()
                    {
                        return Ok(Err(LinkError::NotFound));
                    }
                    tx.query("UPDATE short_links SET destination=$1,expires_at=$2,collection_id=$3,revision=revision+1 WHERE id=$4 AND workspace_id=$5")
                        .bind(destination)
                        .bind(expires_at)
                        .bind(collection_id)
                        .bind(id)
                        .bind(workspace)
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

impl RedirectStore for PostgresLinkStore {
    type Error = laravel::Error;

    async fn resolve<'a>(&'a self, slug: &'a str, now: i64) -> laravel::Result<Option<String>> {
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

impl HostRedirectStore for PostgresLinkStore {
    async fn resolve_for_host<'a>(&'a self, host: &'a str, slug: &'a str, now: i64) -> laravel::Result<Option<String>> {
        db::transaction(async move |tx| {
            tx.query(
                "UPDATE short_links l SET clicks=clicks+1
                 FROM link_domains d JOIN workspaces w ON w.id=d.workspace_id
                 WHERE d.domain_name=$1 AND d.status='verified' AND w.archived_at IS NULL
                   AND l.workspace_id=d.workspace_id AND l.slug=$2 AND NOT l.archived
                   AND (l.expires_at IS NULL OR l.expires_at>$3)
                 RETURNING l.destination",
            )
            .bind(host)
            .bind(slug)
            .bind(now)
            .scalar()
            .await
        })
        .await
    }
}
