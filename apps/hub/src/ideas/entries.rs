//! Writing, reading and deleting one idea.

use super::{
    access::{self, Access, Action},
    placement, tags,
};
use crate::{
    publishing::access::{Row, Visibility},
    workspaces::access::Lock,
};
use laravel::{
    db::{self, FromRow, Transaction},
    validation::invalid,
};
use serde::Serialize;

/// How many images an idea keeps: as many as the longest post carries.
const MAX_MEDIA: usize = 20;

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct NewIdea {
    #[validate(max_length(200))]
    title: Option<String>,
    #[validate(max_length(20000))]
    body: Option<String>,
    group_id: Option<uuid::Uuid>,
    /// Only the author sees it; new ideas are the workspace's unless they say so.
    private: Option<bool>,
    #[validate(max_items(20))]
    tag_ids: Option<Vec<uuid::Uuid>>,
    #[validate(max_items(20))]
    media_ids: Option<Vec<uuid::Uuid>>,
    /// The same key twice saves one idea, so a retried request does not duplicate it.
    #[validate(max_length(64))]
    request_key: Option<String>,
    #[validate(max_length(2048))]
    source_url: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct IdeaChange {
    #[validate(max_length(200))]
    title: Option<String>,
    #[validate(max_length(20000))]
    body: Option<String>,
    /// The tags it carries from now on; absent keeps them.
    #[validate(max_items(20))]
    tag_ids: Option<Vec<uuid::Uuid>>,
    /// Its images from now on; absent keeps them.
    #[validate(max_items(20))]
    media_ids: Option<Vec<uuid::Uuid>>,
    /// The revision the editor started from; a newer one answers 409.
    revision: i64,
}

/// An idea as its editor shows it.
#[derive(Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Detail {
    id: uuid::Uuid,
    title: String,
    body: String,
    group_id: Option<uuid::Uuid>,
    revision: i64,
    visibility: String,
    source_url: Option<String>,
    #[serde(serialize_with = "crate::media::serialize_ids")]
    tag_ids: Option<String>,
    #[serde(serialize_with = "crate::media::serialize_ids")]
    media_ids: Option<String>,
    #[serde(skip)]
    created_by: uuid::Uuid,
}

/// Trimmed title and body; an idea needs at least one of them.
fn text(title: Option<String>, body: Option<String>) -> laravel::Result<(String, String)> {
    let title = title.unwrap_or_default().trim().to_owned();
    let body = body.unwrap_or_default().trim_end().to_owned();
    if title.chars().any(char::is_control) {
        invalid!(title => "Use a title on a single line.");
    }
    if title.is_empty() && body.trim().is_empty() {
        invalid!(body => "Write a title or a few words for the idea.");
    }
    Ok((title, body))
}

fn source(url: Option<String>) -> laravel::Result<Option<String>> {
    let Some(url) = url.map(|url| url.trim().to_owned()).filter(|url| !url.is_empty()) else {
        return Ok(None);
    };
    match url::Url::parse(&url) {
        // Percent-encoding can lengthen the address past what the column holds.
        Ok(parsed) if matches!(parsed.scheme(), "http" | "https") && parsed.as_str().len() <= 2048 => {
            Ok(Some(parsed.into()))
        }
        Ok(parsed) if matches!(parsed.scheme(), "http" | "https") => {
            invalid!(source_url => "Use a shorter web address.")
        }
        _ => invalid!(source_url => "Use a web address that starts with http or https."),
    }
}

pub(crate) async fn create(workspace: uuid::Uuid, actor: uuid::Uuid, input: NewIdea) -> laravel::Result<uuid::Uuid> {
    let (title, body) = text(input.title, input.body)?;
    let source_url = source(input.source_url)?;
    let visibility = if input.private == Some(true) {
        Visibility::Private
    } else {
        Visibility::Workspace
    };
    let request_key = input.request_key.filter(|key| !key.is_empty());
    db::transaction(async move |tx| {
        let access = access::authorize(tx, workspace, actor, Lock::Exclusive).await?;
        if let Some(key) = &request_key {
            let saved = tx
                .query("SELECT id FROM ideas WHERE workspace_id=$1 AND created_by=$2 AND request_key=$3")
                .bind(workspace)
                .bind(actor)
                .bind(key)
                .scalar::<uuid::Uuid>()
                .await?;
            if let Some(id) = saved {
                return Ok(id);
            }
        }
        if let Some(group) = input.group_id {
            super::groups::exists(tx, workspace, group).await?;
        }
        let position = placement::end_of(tx, workspace, input.group_id).await?;
        let now = crate::publishing::now();
        let id = tx
            .query(
                "INSERT INTO ideas(workspace_id,created_by,updated_by,visibility,request_key,title,body,group_id,position,
                                   source_url,created_at,updated_at)
                 VALUES($1,$2,$2,$3,$4,$5,$6,$7,$8,$9,$10,$10) RETURNING id",
            )
            .bind(workspace)
            .bind(actor)
            .bind(stored(visibility))
            .bind(request_key)
            .bind(title)
            .bind(body)
            .bind(input.group_id)
            .bind(position)
            .bind(source_url)
            .bind(now)
            .scalar::<uuid::Uuid>()
            .await?
            .ok_or_else(|| laravel::Error::msg("idea insert returned no id"))?;
        tags::link(tx, workspace, id, input.tag_ids.as_deref().unwrap_or_default()).await?;
        attach(tx, access, workspace, id, visibility, input.media_ids.as_deref().unwrap_or_default()).await?;
        Ok(id)
    })
    .await
}

pub(crate) async fn show(workspace: uuid::Uuid, actor: uuid::Uuid, idea: uuid::Uuid) -> laravel::Result<Detail> {
    db::transaction(async move |tx| {
        let access = access::authorize(tx, workspace, actor, Lock::Shared).await?;
        let detail = tx
            .query(
                "SELECT i.id,i.title,i.body,i.group_id,i.revision,i.visibility,i.source_url,i.created_by,
                    (SELECT string_agg(l.tag_id::text,',') FROM idea_tag_links l WHERE l.idea_id=i.id) AS tag_ids,
                    (SELECT string_agg(m.media_id::text,',' ORDER BY m.position) FROM idea_media m WHERE m.idea_id=i.id) AS media_ids
                 FROM ideas i WHERE i.id=$1 AND i.workspace_id=$2",
            )
            .bind(idea)
            .bind(workspace)
            .select_as::<Detail>()
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| laravel::abort(404))?;
        access.row(Action::View, Row::stored(detail.created_by, &detail.visibility))?;
        Ok(detail)
    })
    .await
}

/// Saves a change and returns the idea's new revision.
pub(crate) async fn update(
    workspace: uuid::Uuid,
    actor: uuid::Uuid,
    idea: uuid::Uuid,
    input: IdeaChange,
) -> laravel::Result<i64> {
    let (title, body) = text(input.title, input.body)?;
    db::transaction(async move |tx| {
        let access = access::authorize(tx, workspace, actor, Lock::Exclusive).await?;
        let (row, revision) = locked(tx, workspace, idea).await?;
        access.row(Action::EditIdea, row)?;
        if revision != input.revision {
            return Err(laravel::abort(409));
        }
        tx.query("UPDATE ideas SET title=$2,body=$3,revision=revision+1,updated_by=$4,updated_at=$5 WHERE id=$1")
            .bind(idea)
            .bind(title)
            .bind(body)
            .bind(actor)
            .bind(crate::publishing::now())
            .statement()
            .await?;
        if let Some(tag_ids) = &input.tag_ids {
            tags::link(tx, workspace, idea, tag_ids).await?;
        }
        if let Some(media_ids) = &input.media_ids {
            attach(tx, access, workspace, idea, row.visibility, media_ids).await?;
        }
        Ok(revision + 1)
    })
    .await
}

pub(crate) async fn delete(workspace: uuid::Uuid, actor: uuid::Uuid, idea: uuid::Uuid) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        let access = access::authorize(tx, workspace, actor, Lock::Exclusive).await?;
        let (row, _) = locked(tx, workspace, idea).await?;
        access.row(Action::DeleteIdea, row)?;
        tx.query("DELETE FROM ideas WHERE id=$1").bind(idea).statement().await?;
        Ok(())
    })
    .await
}

fn stored(visibility: Visibility) -> &'static str {
    match visibility {
        Visibility::Private => "private",
        Visibility::Workspace => "workspace",
    }
}

/// Locks an idea and returns who may see it and its revision; 404 when it is not the workspace's.
async fn locked(tx: &mut Transaction<'_>, workspace: uuid::Uuid, idea: uuid::Uuid) -> laravel::Result<(Row, i64)> {
    let found = tx
        .query("SELECT created_by,visibility,revision FROM ideas WHERE id=$1 AND workspace_id=$2 FOR UPDATE")
        .bind(idea)
        .bind(workspace)
        .select_one()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    Ok((
        Row::stored(found.try_get("created_by")?, &found.try_get::<String>("visibility")?),
        found.try_get("revision")?,
    ))
}

/// Replaces an idea's images. Each must be one the author may read, and seen by the same people as
/// the idea: a shared idea never shows a private image, and a private one never reveals a shared
/// image in use, as with posts.
async fn attach(
    tx: &mut Transaction<'_>,
    access: Access,
    workspace: uuid::Uuid,
    idea: uuid::Uuid,
    visibility: Visibility,
    images: &[uuid::Uuid],
) -> laravel::Result<()> {
    let unique: std::collections::BTreeSet<_> = images.iter().collect();
    if images.len() > MAX_MEDIA || unique.len() != images.len() {
        invalid!(media_ids => "Attach each image once, up to twenty.");
    }
    let list = images.iter().map(uuid::Uuid::to_string).collect::<Vec<_>>().join(",");
    if !images.is_empty() {
        let found = tx
            .query(
                "SELECT created_by,visibility FROM media_files
                  WHERE workspace_id=$1 AND id=ANY(string_to_array($2,',')::uuid[]) FOR SHARE",
            )
            .bind(workspace)
            .bind(&list)
            .select()
            .await?;
        if found.len() != images.len() {
            return Err(laravel::abort(404));
        }
        for found in found {
            let image = Row::stored(found.try_get("created_by")?, &found.try_get::<String>("visibility")?);
            access.row(Action::View, image)?;
            if image.visibility != visibility {
                invalid!(media_ids => "Use images that the same people can see as the idea.");
            }
        }
    }
    tx.query("DELETE FROM idea_media WHERE idea_id=$1")
        .bind(idea)
        .statement()
        .await?;
    if !images.is_empty() {
        tx.query(
            "INSERT INTO idea_media(idea_id,workspace_id,media_id,position)
             SELECT $1,$2,media::uuid,(position-1)::smallint FROM unnest(string_to_array($3,',')) WITH ORDINALITY AS i(media,position)",
        )
        .bind(idea)
        .bind(workspace)
        .bind(&list)
        .statement()
        .await?;
    }
    Ok(())
}
