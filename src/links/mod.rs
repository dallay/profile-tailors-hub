use laravel::db::{self, FromRow, Transaction};
use serde::Serialize;

#[derive(FromRow, Serialize)]
pub(crate) struct Link {
    id: u64,
    slug: String,
    destination: String,
    archived: bool,
    expires_at: Option<i64>,
    clicks: i64,
    revision: i64,
    created_at: i64,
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

pub(crate) async fn list(workspace: u64, user: u64) -> laravel::Result<Vec<Link>> {
    db::transaction(async move |tx| {
        authorize(tx,workspace,user).await?;
        tx.query("SELECT id,slug,destination,archived,expires_at,clicks,revision,created_at FROM short_links WHERE workspace_id=$1 ORDER BY id DESC LIMIT 200")
            .bind(workspace).select_as().await
    }).await
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct Input {
    pub slug: Option<String>,
    pub destination: Option<String>,
    pub expires_at: Option<i64>,
    pub action: Option<String>,
    pub revision: Option<i64>,
}

pub(crate) async fn save(workspace: u64, user: u64, id: Option<u64>, input: Input) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        authorize(tx,workspace,user).await?;
        let now=laravel::now().timestamp().as_second();
        let action=input.action.as_deref().unwrap_or("save");
        if let Some(id)=id {
            let row=tx.query("SELECT revision FROM short_links WHERE id=$1 AND workspace_id=$2 FOR UPDATE")
                .bind(id).bind(workspace).select_one().await?.ok_or_else(||laravel::abort(404))?;
            if input.revision!=Some(row.try_get("revision")?) {return Err(laravel::abort(409))}
            if action=="archive" || action=="restore" {
                tx.query("UPDATE short_links SET archived=$1,revision=revision+1 WHERE id=$2")
                    .bind(action=="archive").bind(id).statement().await?;
                return Ok(())
            }
        } else if action!="save" {return Err(laravel::abort(422))}
        if action!="save" {return Err(laravel::abort(422))}
        let dest=input.destination.as_deref().ok_or_else(||laravel::abort(422))?;
        let url=url::Url::parse(dest).map_err(|_|laravel::abort(422))?;
        if !matches!(url.scheme(),"http"|"https") || url.host_str().is_none() || !url.username().is_empty() || url.password().is_some() || dest.len()>2048 || dest.chars().any(char::is_control) {return Err(laravel::abort(422))}
        if input.expires_at.is_some_and(|v|v<=now || v>253402300799) {return Err(laravel::abort(422))}
        if let Some(id)=id {
            tx.query("UPDATE short_links SET destination=$1,expires_at=$2,revision=revision+1 WHERE id=$3")
                .bind(url.as_str()).bind(input.expires_at).bind(id).statement().await?;
        } else {
            let slug=input.slug.as_deref().filter(|s| (3..=64).contains(&s.len()) && s.bytes().all(|c|c.is_ascii_lowercase() || c.is_ascii_digit() || c==b'-') && *s!="up").ok_or_else(||laravel::abort(422))?;
            let inserted=tx.query("INSERT INTO short_links(workspace_id,slug,destination,expires_at,created_at) VALUES($1,$2,$3,$4,$5) ON CONFLICT(slug) DO NOTHING RETURNING id")
                .bind(workspace).bind(slug).bind(url.as_str()).bind(input.expires_at).bind(now).select_one().await?;
            if inserted.is_none(){return Err(laravel::abort(409))}
        }
        Ok(())
    }).await
}
