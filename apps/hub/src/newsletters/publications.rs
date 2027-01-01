use laravel::{
    db::{self, FromRow, Transaction},
    validation::invalid,
};
use serde::Serialize;

#[derive(Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Publication {
    pub id: uuid::Uuid,
    pub name: String,
    pub description: String,
    pub accent_color: String,
    pub public_enabled: bool,
    /// The language its issues are written in, declared by their email HTML; none until an owner
    /// chooses one.
    pub language: Option<String>,
}

/// The languages a publication can declare, matching the app's own locales.
const LANGUAGES: [&str; 2] = ["en", "es"];

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct NewPublication {
    #[validate(required, max_length(120))]
    name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct AppearanceInput {
    #[validate(required, max_length(120))]
    name: String,
    /// Optional, like the column's empty default: the framework turns an empty field into null.
    #[validate(max_length(500))]
    description: Option<String>,
    #[validate(required, max_length(7))]
    accent_color: String,
    public_enabled: bool,
    /// Empty or missing means no language.
    language: Option<String>,
}

pub(crate) async fn select(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    requested: Option<uuid::Uuid>,
) -> laravel::Result<(Vec<Publication>, Publication)> {
    let mut publications = tx
        .query("SELECT id,name,description,accent_color,public_enabled,language FROM newsletter_publications WHERE workspace_id=$1 ORDER BY id")
        .bind(workspace)
        .select_as::<Publication>()
        .await?;
    if publications.is_empty() && requested.is_none() {
        let now = laravel::now().timestamp().as_second();
        tx.query(
            "INSERT INTO newsletter_publications(workspace_id,name,created_at,updated_at)
             VALUES($1,'Main publication',$2,$2) ON CONFLICT DO NOTHING",
        )
        .bind(workspace)
        .bind(now)
        .statement()
        .await?;
        publications = tx
            .query("SELECT id,name,description,accent_color,public_enabled,language FROM newsletter_publications WHERE workspace_id=$1 ORDER BY id")
            .bind(workspace)
            .select_as::<Publication>()
            .await?;
    }
    let publication = match requested {
        Some(id) => publications
            .iter()
            .find(|publication| publication.id == id)
            .cloned()
            .ok_or_else(|| laravel::abort(404))?,
        None => publications.first().cloned().ok_or_else(|| laravel::abort(500))?,
    };
    Ok((publications, publication))
}

pub(crate) async fn resolve(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    requested: Option<uuid::Uuid>,
) -> laravel::Result<Publication> {
    Ok(select(tx, workspace, requested).await?.1)
}

pub(crate) async fn find(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    requested: Option<uuid::Uuid>,
) -> laravel::Result<Option<Publication>> {
    let row = tx
        .query(
            "SELECT id,name,description,accent_color,public_enabled,language FROM newsletter_publications
             WHERE workspace_id=$1 AND ($2::uuid IS NULL OR id=$2) ORDER BY id LIMIT 1",
        )
        .bind(workspace)
        .bind(requested)
        .select_one()
        .await?;
    match (requested, row) {
        (Some(_), None) => Err(laravel::abort(404)),
        (_, Some(row)) => Ok(Some(Publication {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            description: row.try_get("description")?,
            accent_color: row.try_get("accent_color")?,
            public_enabled: row.try_get("public_enabled")?,
            language: row.try_get("language")?,
        })),
        (None, None) => Ok(None),
    }
}

pub(crate) async fn update_appearance(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    publication: uuid::Uuid,
    input: AppearanceInput,
) -> laravel::Result<()> {
    let name = input.name.trim().to_owned();
    let description = input.description.unwrap_or_default().trim().to_owned();
    let accent = input.accent_color.trim();
    if name.is_empty() || name.chars().any(char::is_control) {
        invalid!(name => "Enter a valid publication name.");
    }
    if accent.len() != 7 || !accent.starts_with('#') || !accent.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit) {
        invalid!(accent_color => "Enter a six-digit hexadecimal color.");
    }
    let accent = accent.to_ascii_lowercase();
    let language = input
        .language
        .map(|language| language.trim().to_owned())
        .filter(|language| !language.is_empty());
    if language
        .as_deref()
        .is_some_and(|language| !LANGUAGES.contains(&language))
    {
        invalid!(language => "Choose English or Spanish, or no language.");
    }
    laravel::db::transaction(async move |tx| {
        super::authorize_owner(tx, workspace, user).await?;
        tx.query(
            "UPDATE newsletter_publications SET name=$1,description=$2,accent_color=$3,public_enabled=$4,updated_at=$5,language=$8
             WHERE id=$6 AND workspace_id=$7 RETURNING id",
        )
        .bind(name)
        .bind(description)
        .bind(accent)
        .bind(input.public_enabled)
        .bind(laravel::now().timestamp().as_second())
        .bind(publication)
        .bind(workspace)
        .bind(language)
        .select_one()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
        Ok(())
    })
    .await
}

#[derive(FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PublicIssue {
    pub id: uuid::Uuid,
    pub subject: String,
    pub body: String,
    pub sent_count: i64,
}

pub(crate) async fn archive(
    publication: uuid::Uuid,
) -> laravel::Result<
    Option<(
        Publication,
        Vec<PublicIssue>,
        Vec<super::recommendations::Recommendation>,
    )>,
> {
    laravel::db::transaction(async move |tx| {
        let publication = tx
            .query(
                "SELECT p.id,p.name,p.description,p.accent_color,p.public_enabled,p.language
                 FROM newsletter_publications p
                 JOIN workspaces w ON w.id=p.workspace_id
                 WHERE p.id=$1 AND w.archived_at IS NULL",
            )
            .bind(publication)
            .select_as::<Publication>()
            .await?
            .into_iter()
            .next();
        let Some(publication) = publication else {
            return Ok(None);
        };
        if !publication.public_enabled {
            return Ok(None);
        }
        let issues = tx
            .query(
                "SELECT c.id,c.subject,c.body,COUNT(*) FILTER (WHERE d.state='sent') AS sent_count
                 FROM newsletter_campaigns c JOIN newsletter_deliveries d ON d.campaign_id=c.id
                 WHERE c.publication_id=$1 AND c.is_automation=false
                 GROUP BY c.id HAVING COUNT(*) FILTER (WHERE d.state='sent')>0
                 ORDER BY c.id DESC LIMIT 50",
            )
            .bind(publication.id)
            .select_as::<PublicIssue>()
            .await?;
        let recommendations = super::recommendations::public_list(tx, publication.id).await?;
        Ok(Some((publication, issues, recommendations)))
    })
    .await
}

pub(crate) async fn create(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    input: NewPublication,
) -> laravel::Result<uuid::Uuid> {
    let name = input.name.trim().to_owned();
    if name.is_empty() || name.chars().any(char::is_control) {
        return Err(laravel::abort(422));
    }
    db::transaction(async move |tx| {
        super::authorize_owner(tx, workspace, user).await?;
        let now = laravel::now().timestamp().as_second();
        let row = tx
            .query(
                "INSERT INTO newsletter_publications(workspace_id,name,created_at,updated_at)
                 VALUES($1,$2,$3,$3) ON CONFLICT DO NOTHING RETURNING id",
            )
            .bind(workspace)
            .bind(name)
            .bind(now)
            .select_one()
            .await?;
        row.map(|row| row.try_get("id"))
            .transpose()?
            .ok_or_else(|| laravel::abort(409))
    })
    .await
}
