use laravel::{
    db::{self, FromRow, Transaction},
    validation::invalid,
};
use serde::Serialize;

#[derive(Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Collection {
    pub id: uuid::Uuid,
    pub name: String,
    pub link_count: i64,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct NewCollection {
    #[validate(required, max_length(120))]
    name: String,
}

async fn authorize_owner(tx: &mut Transaction<'_>, workspace: uuid::Uuid, user: uuid::Uuid) -> laravel::Result<()> {
    let row = tx
        .query("SELECT m.role FROM workspaces w JOIN workspace_memberships m ON m.workspace_id=w.id WHERE w.id=$1 AND w.archived_at IS NULL AND m.user_id=$2 FOR UPDATE OF w,m")
        .bind(workspace)
        .bind(user)
        .select_one()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    if row.try_get::<String>("role")? != "owner" {
        return Err(laravel::abort(403));
    }
    Ok(())
}

pub(crate) async fn list(workspace: uuid::Uuid) -> laravel::Result<Vec<Collection>> {
    db::transaction(async move |tx| {
        tx.query(
            "SELECT c.id,c.name,COUNT(l.id) AS link_count
             FROM link_collections c LEFT JOIN short_links l ON l.collection_id=c.id AND l.workspace_id=c.workspace_id
             WHERE c.workspace_id=$1 GROUP BY c.id ORDER BY lower(c.name),c.id",
        )
        .bind(workspace)
        .select_as::<Collection>()
        .await
    })
    .await
}

pub(crate) async fn create(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    input: NewCollection,
) -> laravel::Result<uuid::Uuid> {
    let name = input.name.trim().to_owned();
    if name.is_empty() || name.chars().any(char::is_control) {
        invalid!(name => "Enter a valid collection name.");
    }
    db::transaction(async move |tx| {
        authorize_owner(tx, workspace, user).await?;
        let now = laravel::now().timestamp().as_second();
        let row = tx
            .query("INSERT INTO link_collections(workspace_id,name,created_at,updated_at) VALUES($1,$2,$3,$3) ON CONFLICT DO NOTHING RETURNING id")
            .bind(workspace)
            .bind(name)
            .bind(now)
            .select_one()
            .await?;
        let Some(row) = row else { return Err(laravel::abort(409)) };
        row.try_get("id")
    })
    .await
}

pub(crate) async fn delete(workspace: uuid::Uuid, user: uuid::Uuid, id: uuid::Uuid) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        authorize_owner(tx, workspace, user).await?;
        tx.query("UPDATE short_links SET collection_id=NULL WHERE workspace_id=$1 AND collection_id=$2")
            .bind(workspace)
            .bind(id)
            .statement()
            .await?;
        tx.query("DELETE FROM link_collections WHERE id=$1 AND workspace_id=$2 RETURNING id")
            .bind(id)
            .bind(workspace)
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        Ok(())
    })
    .await
}
