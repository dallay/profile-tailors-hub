use std::future::Future;

use hickory_resolver::{
    TokioResolver,
    proto::rr::{RData, RecordType},
};
use laravel::{
    db::{self, FromRow},
    validation::invalid,
};
use serde::Serialize;
use url::Url;

pub trait TxtResolver: Send + Sync {
    fn lookup_txt<'a>(&'a self, name: &'a str) -> impl Future<Output = Vec<String>> + Send + 'a;
}

#[derive(Clone, Copy)]
pub struct SystemTxtResolver;

impl TxtResolver for SystemTxtResolver {
    fn lookup_txt<'a>(&'a self, name: &'a str) -> impl Future<Output = Vec<String>> + Send + 'a {
        async move {
            let Ok(builder) = TokioResolver::builder_tokio() else {
                return Vec::new();
            };
            let Ok(resolver) = builder.build() else {
                return Vec::new();
            };
            let Ok(lookup) = resolver.lookup(name, RecordType::TXT).await else {
                return Vec::new();
            };
            lookup
                .answers()
                .iter()
                .filter_map(|record| match &record.data {
                    RData::TXT(txt) => {
                        let mut value = String::new();
                        for chunk in txt.txt_data.iter() {
                            value.push_str(&String::from_utf8_lossy(chunk));
                        }
                        Some(value)
                    }
                    _ => None,
                })
                .collect()
        }
    }
}

#[derive(Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Domain {
    pub id: u64,
    pub name: String,
    pub status: String,
    pub verification_host: String,
    pub verification_token: Option<String>,
    pub created_at: i64,
    pub verified_at: Option<i64>,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct NewDomain {
    #[validate(required, max_length(253))]
    name: String,
}

fn normalize_domain(value: &str) -> laravel::Result<String> {
    let value = value.trim().trim_end_matches('.').to_ascii_lowercase();
    if value.is_empty() || value.chars().any(char::is_control) || !value.contains('.') {
        invalid!(name => "Enter a valid domain name.");
    }
    let url = Url::parse(&format!("http://{value}")).map_err(|_| laravel::abort(422))?;
    if url.host_str() != Some(value.as_str()) || url.path() != "/" || url.port().is_some() || url.query().is_some() {
        invalid!(name => "Enter a hostname without a URL path or port.");
    }
    Ok(value)
}

pub(crate) async fn list(workspace: u64, user: u64) -> laravel::Result<Vec<Domain>> {
    db::transaction(async move |tx| {
        let row = tx
            .query("SELECT m.role FROM workspaces w JOIN workspace_memberships m ON m.workspace_id=w.id WHERE w.id=$1 AND w.archived_at IS NULL AND m.user_id=$2")
            .bind(workspace)
            .bind(user)
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        let owner = row.try_get::<String>("role")? == "owner";
        tx.query(
            "SELECT id,domain_name AS name,status,verification_host,
                    CASE WHEN $2 THEN verification_token ELSE NULL END AS verification_token,created_at,verified_at
             FROM link_domains WHERE workspace_id=$1 ORDER BY domain_name,id",
        )
        .bind(workspace)
        .bind(owner)
        .select_as::<Domain>()
        .await
    })
    .await
}

pub(crate) async fn create(workspace: u64, user: u64, input: NewDomain) -> laravel::Result<u64> {
    let domain = normalize_domain(&input.name)?;
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| laravel::abort(500))?;
    let token = bytes.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    let verification_host = format!("_profiletailors-verification.{domain}");
    db::transaction(async move |tx| {
        authorize_owner_tx(tx, workspace, user).await?;
        if tx.query("SELECT id FROM link_domains WHERE domain_name=$1")
            .bind(&domain)
            .select_one()
            .await?
            .is_some()
        {
            return Err(laravel::abort(409));
        }
        let now = laravel::now().timestamp().as_second();
        let row = tx
            .query(
                "INSERT INTO link_domains(workspace_id,domain_name,verification_host,verification_token,status,created_at,updated_at)
                 VALUES($1,$2,$3,$4,'pending',$5,$5) ON CONFLICT DO NOTHING RETURNING id",
            )
            .bind(workspace)
            .bind(domain)
            .bind(verification_host)
            .bind(token)
            .bind(now)
            .select_one()
            .await?;
        let Some(row) = row else { return Err(laravel::abort(409)) };
        Ok(row.try_get("id")?)
    })
    .await
}

pub async fn verify_with(resolver: &impl TxtResolver, workspace: u64, user: u64, id: u64) -> laravel::Result<bool> {
    let (verification_host, token, status) = db::transaction(async move |tx| {
        authorize_owner_tx(tx, workspace, user).await?;
        let row = tx.query("SELECT verification_host,verification_token,status FROM link_domains WHERE id=$1 AND workspace_id=$2 FOR UPDATE")
            .bind(id)
            .bind(workspace)
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        Ok((row.try_get::<String>("verification_host")?, row.try_get::<String>("verification_token")?, row.try_get::<String>("status")?))
    })
    .await?;
    if status == "verified" {
        return Ok(true);
    }
    let expected = format!("profiletailors-link-domain={token}");
    let records = resolver.lookup_txt(&verification_host).await;
    if !records.iter().any(|record| record.trim() == expected) {
        return Ok(false);
    }
    db::transaction(async move |tx| {
        authorize_owner_tx(tx, workspace, user).await?;
        let verified_at = laravel::now().timestamp().as_second();
        let updated = tx
            .query("UPDATE link_domains SET status='verified',verified_at=$1,updated_at=$1 WHERE id=$2 AND workspace_id=$3 AND status='pending' AND verification_token=$4 RETURNING id")
            .bind(verified_at)
            .bind(id)
            .bind(workspace)
            .bind(token)
            .select_one()
            .await?;
        Ok(updated.is_some())
    })
    .await
}

async fn authorize_owner_tx(tx: &mut laravel::db::Transaction<'_>, workspace: u64, user: u64) -> laravel::Result<()> {
    let row = tx
        .query("SELECT m.role FROM workspaces w JOIN workspace_memberships m ON m.workspace_id=w.id WHERE w.id=$1 AND w.archived_at IS NULL AND m.user_id=$2")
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

pub(crate) async fn delete(workspace: u64, user: u64, id: u64) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        authorize_owner_tx(tx, workspace, user).await?;
        tx.query("DELETE FROM link_domains WHERE id=$1 AND workspace_id=$2 RETURNING id")
            .bind(id)
            .bind(workspace)
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        Ok(())
    })
    .await
}
