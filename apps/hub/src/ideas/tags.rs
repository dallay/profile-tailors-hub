//! Labels an idea carries, shared by the whole workspace.

use super::access::{self, Access, Action};
use crate::workspaces::access::Lock;
use laravel::{
    db::{self, Transaction},
    validation::invalid,
};

pub(crate) const COLORS: [&str; 9] = [
    "gray", "red", "orange", "amber", "green", "teal", "blue", "violet", "pink",
];

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct NewTag {
    #[validate(required, max_length(40))]
    name: String,
    #[validate(required, max_length(16))]
    color: String,
}

pub(crate) async fn create(workspace: uuid::Uuid, actor: uuid::Uuid, input: NewTag) -> laravel::Result<uuid::Uuid> {
    let name = input.name.trim().to_owned();
    if name.is_empty() || name.chars().any(char::is_control) {
        invalid!(name => "Enter a name for the tag.");
    }
    if !COLORS.contains(&input.color.as_str()) {
        invalid!(color => "Choose one of the tag colours.");
    }
    db::transaction(async move |tx| {
        access::authorize(tx, workspace, actor, Lock::Exclusive).await?;
        let id = tx
            .query(
                "INSERT INTO idea_tags(workspace_id,name,color,created_by,created_at) VALUES($1,$2,$3,$4,$5)
                 ON CONFLICT DO NOTHING RETURNING id",
            )
            .bind(workspace)
            .bind(name)
            .bind(input.color)
            .bind(actor)
            .bind(crate::publishing::now())
            .scalar::<uuid::Uuid>()
            .await?;
        match id {
            Some(id) => Ok(id),
            None => invalid!(name => "A tag with this name already exists."),
        }
    })
    .await
}

pub(crate) async fn delete(workspace: uuid::Uuid, actor: uuid::Uuid, tag: uuid::Uuid) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        let access = access::authorize(tx, workspace, actor, Lock::Exclusive).await?;
        let row = tx
            .query("SELECT created_by FROM idea_tags WHERE id=$1 AND workspace_id=$2 FOR UPDATE")
            .bind(tag)
            .bind(workspace)
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        access.row(Action::DeleteBoardItem, Access::shared(row.try_get("created_by")?))?;
        tx.query("DELETE FROM idea_tags WHERE id=$1")
            .bind(tag)
            .statement()
            .await?;
        Ok(())
    })
    .await
}

/// Replaces an idea's tags. 422 when one is not the workspace's.
pub(crate) async fn link(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    idea: uuid::Uuid,
    tags: &[uuid::Uuid],
) -> laravel::Result<()> {
    let list = tags.iter().map(uuid::Uuid::to_string).collect::<Vec<_>>().join(",");
    let found = tx
        .query(
            "SELECT count(DISTINCT id) FROM idea_tags
              WHERE workspace_id=$1 AND id=ANY(string_to_array(NULLIF($2,''),',')::uuid[])",
        )
        .bind(workspace)
        .bind(&list)
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    let distinct: std::collections::BTreeSet<_> = tags.iter().collect();
    if found != distinct.len() as i64 {
        invalid!(tag_ids => "Choose tags from this workspace.");
    }
    tx.query("DELETE FROM idea_tag_links WHERE idea_id=$1")
        .bind(idea)
        .statement()
        .await?;
    if !tags.is_empty() {
        tx.query(
            "INSERT INTO idea_tag_links(idea_id,tag_id,workspace_id)
             SELECT DISTINCT $1,tag::uuid,$2 FROM unnest(string_to_array($3,',')) AS t(tag)",
        )
        .bind(idea)
        .bind(workspace)
        .bind(&list)
        .statement()
        .await?;
    }
    Ok(())
}
