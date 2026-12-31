//! Templates: reusable starting points for ideas, kept beside the board. Each is private to its
//! author or shared with the workspace, with the same rules as ideas.

use super::access::{self, Action};
use crate::{publishing::access::Row, workspaces::access::Lock};
use laravel::{
    db::{self, FromRow, Transaction},
    validation::invalid,
};
use serde::Serialize;

/// How many templates the page carries; beyond it the page says it left some out.
const LIMIT: i64 = 500;

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct NewTemplate {
    #[validate(max_length(120))]
    title: Option<String>,
    #[validate(max_length(16))]
    icon: Option<String>,
    #[validate(max_length(200))]
    description: Option<String>,
    #[validate(max_length(5000))]
    body: Option<String>,
    /// Only the author sees it; new templates are the workspace's unless they say so.
    private: Option<bool>,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct TemplateChange {
    #[validate(max_length(120))]
    title: Option<String>,
    #[validate(max_length(16))]
    icon: Option<String>,
    #[validate(max_length(200))]
    description: Option<String>,
    #[validate(max_length(5000))]
    body: Option<String>,
    /// The revision the editor started from; a newer one answers 409.
    revision: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Templates {
    templates: Vec<Template>,
    /// Whether there were more templates than the page carries.
    truncated: bool,
}

#[derive(Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
struct TemplateRow {
    id: uuid::Uuid,
    title: String,
    icon: Option<String>,
    description: String,
    body: String,
    visibility: String,
    revision: i64,
    updated_at: i64,
    /// The author's display name; attribution only.
    author: String,
    #[serde(skip)]
    created_by: uuid::Uuid,
}

/// A template with what the reader may do to it. The flags only shape the page; every request is
/// decided again on the server.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Template {
    #[serde(flatten)]
    template: TemplateRow,
    mine: bool,
    can_delete: bool,
}

/// The templates the reader may see, most recently changed first.
pub(crate) async fn list(workspace: uuid::Uuid, actor: uuid::Uuid) -> laravel::Result<Templates> {
    db::transaction(async move |tx| {
        let access = access::authorize(tx, workspace, actor, Lock::Shared).await?;
        let mut rows = tx
            .query(
                "SELECT t.id,t.title,t.icon,t.description,t.body,t.visibility,t.revision,t.updated_at,t.created_by,u.name AS author
                   FROM idea_templates t JOIN users u ON u.id=t.created_by
                  WHERE t.workspace_id=$1 AND (t.visibility='workspace' OR t.created_by=$2)
                  ORDER BY t.change_order DESC LIMIT $3",
            )
            .bind(workspace)
            .bind(actor)
            .bind(LIMIT + 1)
            .select_as::<TemplateRow>()
            .await?;
        let truncated = rows.len() as i64 > LIMIT;
        rows.truncate(LIMIT as usize);
        let templates = rows
            .into_iter()
            .map(|template| {
                let row = Row::stored(template.created_by, &template.visibility);
                Template {
                    mine: template.created_by == actor,
                    can_delete: access.allows(Action::Delete, row),
                    template,
                }
            })
            .collect();
        Ok(Templates { templates, truncated })
    })
    .await
}

pub(crate) async fn create(
    workspace: uuid::Uuid,
    actor: uuid::Uuid,
    input: NewTemplate,
) -> laravel::Result<uuid::Uuid> {
    let text = text(input.title, input.icon, input.description, input.body)?;
    let visibility = if input.private == Some(true) {
        "private"
    } else {
        "workspace"
    };
    db::transaction(async move |tx| {
        access::authorize(tx, workspace, actor, Lock::Exclusive).await?;
        let now = crate::publishing::now();
        tx.query(
            "INSERT INTO idea_templates(workspace_id,created_by,updated_by,visibility,title,icon,description,body,
                                        created_at,updated_at)
             VALUES($1,$2,$2,$3,$4,$5,$6,$7,$8,$8) RETURNING id",
        )
        .bind(workspace)
        .bind(actor)
        .bind(visibility)
        .bind(text.title)
        .bind(text.icon)
        .bind(text.description)
        .bind(text.body)
        .bind(now)
        .scalar::<uuid::Uuid>()
        .await?
        .ok_or_else(|| laravel::Error::msg("template insert returned no id"))
    })
    .await
}

/// Saves a change and returns the template's new revision.
pub(crate) async fn update(
    workspace: uuid::Uuid,
    actor: uuid::Uuid,
    template: uuid::Uuid,
    input: TemplateChange,
) -> laravel::Result<i64> {
    let text = text(input.title, input.icon, input.description, input.body)?;
    db::transaction(async move |tx| {
        let access = access::authorize(tx, workspace, actor, Lock::Exclusive).await?;
        let (row, revision) = locked(tx, workspace, template).await?;
        access.row(Action::Edit, row)?;
        if revision != input.revision {
            return Err(laravel::abort(409));
        }
        tx.query(
            "UPDATE idea_templates SET title=$2,icon=$3,description=$4,body=$5,revision=revision+1,updated_by=$6,
                    updated_at=$7,change_order=nextval('idea_templates_change_order') WHERE id=$1",
        )
        .bind(template)
        .bind(text.title)
        .bind(text.icon)
        .bind(text.description)
        .bind(text.body)
        .bind(actor)
        .bind(crate::publishing::now())
        .statement()
        .await?;
        Ok(revision + 1)
    })
    .await
}

pub(crate) async fn delete(workspace: uuid::Uuid, actor: uuid::Uuid, template: uuid::Uuid) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        let access = access::authorize(tx, workspace, actor, Lock::Exclusive).await?;
        let (row, _) = locked(tx, workspace, template).await?;
        access.row(Action::Delete, row)?;
        tx.query("DELETE FROM idea_templates WHERE id=$1")
            .bind(template)
            .statement()
            .await?;
        Ok(())
    })
    .await
}

/// What a template says, checked and trimmed.
struct Text {
    title: String,
    icon: Option<String>,
    description: String,
    body: String,
}

/// A required single-line name, an optional icon without spaces, a single-line description, and the
/// body as written.
fn text(
    title: Option<String>,
    icon: Option<String>,
    description: Option<String>,
    body: Option<String>,
) -> laravel::Result<Text> {
    let title = title.unwrap_or_default().trim().to_owned();
    if title.is_empty() {
        invalid!(title => "Give the template a name.");
    }
    if title.chars().any(char::is_control) {
        invalid!(title => "Use a name on a single line.");
    }
    let icon = icon.map(|icon| icon.trim().to_owned()).filter(|icon| !icon.is_empty());
    if icon.as_deref().is_some_and(|icon| !icon.chars().all(fits_an_icon)) {
        invalid!(icon => "Pick an emoji for the icon.");
    }
    let description = description.unwrap_or_default().trim().to_owned();
    if description.chars().any(char::is_control) {
        invalid!(description => "Keep the description on a single line.");
    }
    Ok(Text {
        title,
        icon,
        description,
        body: body.unwrap_or_default().trim_end().to_owned(),
    })
}

/// An emoji, not a word: no letters or digits in any script, spaces or control characters. Unicode
/// calls some emoji letters (ℹ️, Ⓜ️, 🅰️), so letters in the symbol blocks emoji live in still fit.
fn fits_an_icon(c: char) -> bool {
    let emoji_block = matches!(c as u32, 0x2100..=0x2BFF | 0x1F000..=0x1FAFF);
    !(c.is_whitespace() || c.is_control() || c.is_ascii_alphanumeric() || (c.is_alphanumeric() && !emoji_block))
}

/// Locks a template and returns who may see it and its revision; 404 when it is not the workspace's.
async fn locked(tx: &mut Transaction<'_>, workspace: uuid::Uuid, template: uuid::Uuid) -> laravel::Result<(Row, i64)> {
    let found = tx
        .query("SELECT created_by,visibility,revision FROM idea_templates WHERE id=$1 AND workspace_id=$2 FOR UPDATE")
        .bind(template)
        .bind(workspace)
        .select_one()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    Ok((
        Row::stored(found.try_get("created_by")?, &found.try_get::<String>("visibility")?),
        found.try_get("revision")?,
    ))
}
