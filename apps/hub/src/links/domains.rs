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
    async fn lookup_txt(&self, name: &str) -> Vec<String> {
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

#[derive(Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Domain {
    pub id: uuid::Uuid,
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

pub(crate) async fn list(workspace: uuid::Uuid, user: uuid::Uuid) -> laravel::Result<Vec<Domain>> {
    db::transaction(async move |tx| {
        let owner =
            crate::workspaces::access::is_owner(tx, workspace, user, crate::workspaces::access::Lock::Unlocked).await?;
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

fn is_unique_violation(error: &laravel::Error) -> bool {
    matches!(
        error.downcast_ref::<db::DatabaseError>(),
        Some(db::DatabaseError::Database(server)) if server.code.as_deref() == Some("23505")
    )
}

pub(crate) async fn create(workspace: uuid::Uuid, user: uuid::Uuid, input: NewDomain) -> laravel::Result<uuid::Uuid> {
    let domain = normalize_domain(&input.name)?;
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| laravel::abort(500))?;
    let token = bytes.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    let verification_host = format!("_profiletailors-verification.{domain}");
    db::transaction(async move |tx| {
        crate::workspaces::access::require_owner(
            tx,
            workspace,
            user,
            crate::workspaces::access::Lock::Unlocked,
        )
        .await?;
        if tx
            .query("SELECT id FROM link_domains WHERE workspace_id=$1 AND domain_name=$2")
            .bind(workspace)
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
                 VALUES($1,$2,$3,$4,'pending',$5,$5) ON CONFLICT (workspace_id, domain_name) DO NOTHING RETURNING id",
            )
            .bind(workspace)
            .bind(domain)
            .bind(verification_host)
            .bind(token)
            .bind(now)
            .select_one()
            .await?;
        let Some(row) = row else { return Err(laravel::abort(409)) };
        row.try_get("id")
    })
    .await
}

pub async fn verify_with(
    resolver: &impl TxtResolver,
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    id: uuid::Uuid,
) -> laravel::Result<bool> {
    let (domain_name, verification_host, token, status) = db::transaction(async move |tx| {
        crate::workspaces::access::require_owner(tx, workspace, user, crate::workspaces::access::Lock::Unlocked)
            .await?;
        let row = tx
            .query(
                "SELECT domain_name,verification_host,verification_token,status
                 FROM link_domains WHERE id=$1 AND workspace_id=$2 FOR UPDATE",
            )
            .bind(id)
            .bind(workspace)
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        Ok((
            row.try_get::<String>("domain_name")?,
            row.try_get::<String>("verification_host")?,
            row.try_get::<String>("verification_token")?,
            row.try_get::<String>("status")?,
        ))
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
        crate::workspaces::access::require_owner(
            tx,
            workspace,
            user,
            crate::workspaces::access::Lock::Unlocked,
        )
        .await?;
        // Serialize verifications per domain so competing pending cleanup cannot deadlock on row locks.
        tx.query("SELECT pg_advisory_xact_lock(hashtextextended('link-domain-verify:' || $1, 0))")
            .bind(&domain_name)
            .statement()
            .await?;
        if tx
            .query("SELECT id FROM link_domains WHERE domain_name=$1 AND status='verified' AND id<>$2")
            .bind(&domain_name)
            .bind(id)
            .select_one()
            .await?
            .is_some()
        {
            return Err(laravel::abort(409));
        }
        let verified_at = laravel::now().timestamp().as_second();
        let updated = tx
            .query("UPDATE link_domains SET status='verified',verified_at=$1,updated_at=$1 WHERE id=$2 AND workspace_id=$3 AND status='pending' AND verification_token=$4 RETURNING id")
            .bind(verified_at)
            .bind(id)
            .bind(workspace)
            .bind(token)
            .select_one()
            .await
            .map_err(|error| if is_unique_violation(&error) { laravel::abort(409) } else { error })?;
        if updated.is_some() {
            tx.query("DELETE FROM link_domains WHERE domain_name=$1 AND status='pending' AND id<>$2")
                .bind(&domain_name)
                .bind(id)
                .statement()
                .await?;
            return Ok(true);
        }
        let already_verified = tx
            .query("SELECT id FROM link_domains WHERE id=$1 AND workspace_id=$2 AND status='verified'")
            .bind(id)
            .bind(workspace)
            .select_one()
            .await?
            .is_some();
        Ok(already_verified)
    })
    .await
}

pub(crate) async fn delete(workspace: uuid::Uuid, user: uuid::Uuid, id: uuid::Uuid) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        crate::workspaces::access::require_owner(tx, workspace, user, crate::workspaces::access::Lock::Unlocked)
            .await?;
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
