//! The board's columns. Unassigned is not a row: it is every idea without a group.

use super::{
    access::{self, Access, Action},
    placement::GAP,
};
use crate::workspaces::access::Lock;
use laravel::{
    db::{self, Transaction},
    validation::invalid,
};

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct GroupName {
    #[validate(required, max_length(60))]
    name: String,
}

fn clean(name: &str) -> laravel::Result<String> {
    let name = name.trim();
    if name.is_empty() || name.chars().any(char::is_control) {
        invalid!(name => "Enter a name for the group.");
    }
    Ok(name.to_owned())
}

/// 422 unless the group is one of the workspace's.
pub(crate) async fn exists(tx: &mut Transaction<'_>, workspace: uuid::Uuid, group: uuid::Uuid) -> laravel::Result<()> {
    tx.query("SELECT id FROM idea_groups WHERE id=$1 AND workspace_id=$2")
        .bind(group)
        .bind(workspace)
        .select_one()
        .await?
        .map(|_| ())
        .ok_or_else(|| laravel::abort(422))
}

pub(crate) async fn create(workspace: uuid::Uuid, actor: uuid::Uuid, input: GroupName) -> laravel::Result<uuid::Uuid> {
    let name = clean(&input.name)?;
    db::transaction(async move |tx| {
        access::authorize(tx, workspace, actor, Lock::Exclusive).await?;
        tx.query(
            "INSERT INTO idea_groups(workspace_id,name,position,created_by,created_at)
             SELECT $1,$2,COALESCE(max(position),0)+$4,$3,$5 FROM idea_groups WHERE workspace_id=$1
             RETURNING id",
        )
        .bind(workspace)
        .bind(name)
        .bind(actor)
        .bind(GAP)
        .bind(crate::publishing::now())
        .scalar::<uuid::Uuid>()
        .await?
        .ok_or_else(|| laravel::Error::msg("group insert returned no id"))
    })
    .await
}

/// Renaming a starting group gives it a name of its own; it stops following the reader's language.
pub(crate) async fn rename(
    workspace: uuid::Uuid,
    actor: uuid::Uuid,
    group: uuid::Uuid,
    input: GroupName,
) -> laravel::Result<()> {
    let name = clean(&input.name)?;
    db::transaction(async move |tx| {
        let access = access::authorize(tx, workspace, actor, Lock::Exclusive).await?;
        let author = locked(tx, workspace, group).await?;
        access.row(Action::EditBoard, Access::shared(author))?;
        tx.query("UPDATE idea_groups SET name=$2 WHERE id=$1")
            .bind(group)
            .bind(name)
            .statement()
            .await?;
        Ok(())
    })
    .await
}

/// Deletes a group; its ideas, every author's, join the end of Unassigned in their order.
pub(crate) async fn delete(workspace: uuid::Uuid, actor: uuid::Uuid, group: uuid::Uuid) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        let access = access::authorize(tx, workspace, actor, Lock::Exclusive).await?;
        let author = locked(tx, workspace, group).await?;
        access.row(Action::DeleteBoardItem, Access::shared(author))?;
        let start = super::placement::end_of(tx, workspace, None).await?;
        tx.query(
            "UPDATE ideas i SET group_id=NULL, position=$3 + (o.n-1)*$4
               FROM (SELECT id, row_number() OVER (ORDER BY position,id) AS n
                       FROM ideas WHERE workspace_id=$1 AND group_id=$2) o
              WHERE i.id=o.id",
        )
        .bind(workspace)
        .bind(group)
        .bind(start)
        .bind(GAP)
        .statement()
        .await?;
        tx.query("DELETE FROM idea_groups WHERE id=$1")
            .bind(group)
            .statement()
            .await?;
        Ok(())
    })
    .await
}

/// Locks the group and returns who added it; 404 when it is not the workspace's.
async fn locked(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    group: uuid::Uuid,
) -> laravel::Result<Option<uuid::Uuid>> {
    let row = tx
        .query("SELECT created_by FROM idea_groups WHERE id=$1 AND workspace_id=$2 FOR UPDATE")
        .bind(group)
        .bind(workspace)
        .select_one()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    row.try_get("created_by")
}
