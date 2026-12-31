//! The board page: every column, the ideas the reader may see, and the workspace's tags.

use super::access::{self, Access, Action};
use crate::{publishing::access::Row, workspaces::access::Lock};
use laravel::db::{self, FromRow};
use serde::Serialize;

/// How many ideas one page of the board carries. Beyond it the page says it left some out.
const LIMIT: i64 = 1000;
/// How much of an idea's text a card shows; the editor reads the rest.
const EXCERPT: i32 = 280;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Board {
    groups: Vec<Group>,
    ideas: Vec<Card>,
    tags: Vec<Tag>,
    /// Whether there were more ideas than the page carries.
    truncated: bool,
}

#[derive(FromRow)]
struct GroupRow {
    id: uuid::Uuid,
    name: Option<String>,
    preset: Option<String>,
    created_by: Option<uuid::Uuid>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Group {
    id: uuid::Uuid,
    /// None for a starting group nobody renamed; `preset` names it then.
    name: Option<String>,
    preset: Option<String>,
    can_delete: bool,
}

#[derive(Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
struct CardRow {
    id: uuid::Uuid,
    title: String,
    excerpt: String,
    group_id: Option<uuid::Uuid>,
    revision: i64,
    visibility: String,
    source_url: Option<String>,
    updated_at: i64,
    /// The author's display name; attribution only.
    author: String,
    #[serde(serialize_with = "crate::media::serialize_ids")]
    tag_ids: Option<String>,
    #[serde(serialize_with = "crate::media::serialize_ids")]
    media_ids: Option<String>,
    #[serde(skip)]
    created_by: uuid::Uuid,
}

/// An idea on the board, with what the reader may do to it. The flags only shape the page; every
/// request is decided again on the server.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Card {
    #[serde(flatten)]
    idea: CardRow,
    mine: bool,
    can_delete: bool,
}

#[derive(FromRow)]
struct TagRow {
    id: uuid::Uuid,
    name: String,
    color: String,
    created_by: Option<uuid::Uuid>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Tag {
    id: uuid::Uuid,
    name: String,
    color: String,
    can_delete: bool,
}

/// The board's columns and tags without its ideas: what another page needs to file a new idea.
#[derive(Serialize)]
pub(crate) struct Labels {
    groups: Vec<Group>,
    tags: Vec<Tag>,
}

pub(crate) async fn labels(workspace: uuid::Uuid, actor: uuid::Uuid) -> laravel::Result<Labels> {
    db::transaction(async move |tx| {
        let access = access::authorize(tx, workspace, actor, Lock::Shared).await?;
        Ok(Labels {
            groups: groups(tx, &access, workspace).await?,
            tags: tags(tx, &access, workspace).await?,
        })
    })
    .await
}

async fn groups(tx: &mut db::Transaction<'_>, access: &Access, workspace: uuid::Uuid) -> laravel::Result<Vec<Group>> {
    Ok(tx
        .query("SELECT id,name,preset,created_by FROM idea_groups WHERE workspace_id=$1 ORDER BY position,id")
        .bind(workspace)
        .select_as::<GroupRow>()
        .await?
        .into_iter()
        .map(|group| Group {
            can_delete: access.allows(Action::DeleteBoardItem, Access::shared(group.created_by)),
            id: group.id,
            name: group.name,
            preset: group.preset,
        })
        .collect())
}

async fn tags(tx: &mut db::Transaction<'_>, access: &Access, workspace: uuid::Uuid) -> laravel::Result<Vec<Tag>> {
    Ok(tx
        .query("SELECT id,name,color,created_by FROM idea_tags WHERE workspace_id=$1 ORDER BY lower(name),id")
        .bind(workspace)
        .select_as::<TagRow>()
        .await?
        .into_iter()
        .map(|tag| Tag {
            can_delete: access.allows(Action::DeleteBoardItem, Access::shared(tag.created_by)),
            id: tag.id,
            name: tag.name,
            color: tag.color,
        })
        .collect())
}

pub(crate) async fn read(workspace: uuid::Uuid, actor: uuid::Uuid) -> laravel::Result<Board> {
    db::transaction(async move |tx| {
        let access = access::authorize(tx, workspace, actor, Lock::Shared).await?;
        let groups = groups(tx, &access, workspace).await?;
        let mut rows = tx
            .query(
                "SELECT i.id,i.title,left(i.body,$3) AS excerpt,i.group_id,i.revision,i.visibility,i.source_url,
                        i.updated_at,i.created_by,u.name AS author,
                    (SELECT string_agg(l.tag_id::text,',') FROM idea_tag_links l WHERE l.idea_id=i.id) AS tag_ids,
                    (SELECT string_agg(m.media_id::text,',' ORDER BY m.position) FROM idea_media m WHERE m.idea_id=i.id) AS media_ids
                 FROM ideas i JOIN users u ON u.id=i.created_by
                 WHERE i.workspace_id=$1 AND (i.visibility='workspace' OR i.created_by=$2)
                 ORDER BY i.group_id, i.position, i.id
                 LIMIT $4",
            )
            .bind(workspace)
            .bind(actor)
            .bind(EXCERPT)
            .bind(LIMIT + 1)
            .select_as::<CardRow>()
            .await?;
        let truncated = rows.len() as i64 > LIMIT;
        rows.truncate(LIMIT as usize);
        let ideas = rows
            .into_iter()
            .map(|idea| Card {
                mine: idea.created_by == actor,
                can_delete: access.allows(Action::Delete, Row::stored(idea.created_by, &idea.visibility)),
                idea,
            })
            .collect();
        let tags = tags(tx, &access, workspace).await?;
        Ok(Board {
            groups,
            ideas,
            tags,
            truncated,
        })
    })
    .await
}
