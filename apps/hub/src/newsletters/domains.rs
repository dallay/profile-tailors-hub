use laravel::{
    db::{self, FromRow, Transaction},
    validation::invalid,
};
use serde::Serialize;
use serde_json::Value;
use url::Url;

use crate::{config::services::ResendReconciliation, newsletters::providers};

use super::infrastructure::resend_api::{ResendApiClient, ResendDomain};

#[derive(Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Domain {
    pub id: uuid::Uuid,
    pub name: String,
    pub region: String,
    pub status: String,
    pub records: Value,
    pub in_use: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct NewDomain {
    #[validate(required, max_length(253))]
    name: String,
    #[validate(required, max_length(32))]
    region: String,
}

pub(crate) async fn list(tx: &mut Transaction<'_>, workspace: uuid::Uuid) -> laravel::Result<Vec<Domain>> {
    tx.query(
        "SELECT d.id,d.domain_name AS name,d.region,d.status,d.records,
         EXISTS(SELECT 1 FROM newsletter_publication_senders s WHERE s.domain_id=d.id AND s.workspace_id=d.workspace_id) AS in_use
         FROM newsletter_domains d
         WHERE d.workspace_id=$1 AND d.provider='resend' ORDER BY d.domain_name,d.id",
    )
    .bind(workspace)
    .select_as::<Domain>()
    .await
}

fn normalize_domain(value: &str) -> laravel::Result<String> {
    let value = value.trim().trim_end_matches('.').to_ascii_lowercase();
    if value.is_empty() || value.chars().any(char::is_control) || !value.contains('.') {
        invalid!(name => "Enter a valid domain name.");
    }
    let url = Url::parse(&format!("https://{value}")).map_err(|_| laravel::abort(422))?;
    if url.host_str() != Some(value.as_str()) || url.path() != "/" || url.query().is_some() {
        invalid!(name => "Enter a hostname without a URL path.");
    }
    Ok(value)
}

fn provider(api_key: String) -> laravel::Result<ResendApiClient> {
    ResendApiClient::new(
        api_key,
        laravel::config().section::<ResendReconciliation>().api_base_url.clone(),
    )
}

fn records_json(domain: &ResendDomain) -> laravel::Result<Value> {
    serde_json::to_value(&domain.records).map_err(|error| laravel::Error::msg(error.to_string()))
}

async fn authorize_workspace_owner(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    user: uuid::Uuid,
) -> laravel::Result<()> {
    super::authorize_owner(tx, workspace, user).await
}

pub(crate) async fn create(workspace: uuid::Uuid, user: uuid::Uuid, input: NewDomain) -> laravel::Result<uuid::Uuid> {
    let name = normalize_domain(&input.name)?;
    let lookup_name = name.clone();
    let region = input.region.trim().to_owned();
    if !matches!(
        region.as_str(),
        "us-east-1" | "eu-west-1" | "sa-east-1" | "ap-northeast-1"
    ) {
        invalid!(region => "Select a supported Resend region.");
    }
    db::transaction(async move |tx| {
        authorize_workspace_owner(tx, workspace, user).await?;
        if tx
            .query("SELECT id FROM newsletter_domains WHERE workspace_id=$1 AND provider='resend' AND domain_name=$2")
            .bind(workspace)
            .bind(&lookup_name)
            .select_one()
            .await?
            .is_some()
        {
            return Err(laravel::abort(409));
        }
        Ok(())
    })
    .await?;
    let api_key = providers::resend_key(workspace)
        .await?
        .ok_or_else(|| laravel::abort(409))?;
    let provider = provider(api_key)?;
    let remote = provider.create_domain(&name, &region).await?;
    let records = records_json(&remote)?;
    let remote_id = remote.id.clone();
    let remote_id_for_store = remote_id.clone();
    let remote_name = remote.name.clone();
    let remote_region = remote.region.clone();
    let remote_status = remote.status.clone();
    match db::transaction(async move |tx| {
        authorize_workspace_owner(tx, workspace, user).await?;
        let now = laravel::now().timestamp().as_second();
        let row = tx
            .query(
                "INSERT INTO newsletter_domains(workspace_id,provider,provider_domain_id,domain_name,region,status,records,created_at,updated_at)
                 VALUES($1,'resend',$2,$3,$4,$5,$6,$7,$7) ON CONFLICT DO NOTHING RETURNING id",
            )
            .bind(workspace)
            .bind(remote_id_for_store)
            .bind(remote_name)
            .bind(remote_region)
            .bind(remote_status)
            .bind(records)
            .bind(now)
            .select_one()
            .await?;
        let Some(row) = row else { return Err(laravel::abort(409)) };
        let id: uuid::Uuid = row.try_get("id")?;
        crate::outbox::enqueue(tx, &super::Changed { workspace_id: workspace, action: "newsletter_domain_created" }).await?;
        Ok(id)
    })
    .await {
        Ok(id) => Ok(id),
        Err(error) => {
            let _ = provider.delete_domain(&remote_id).await;
            Err(error)
        }
    }
}

pub(crate) async fn refresh(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    id: uuid::Uuid,
    verify: bool,
) -> laravel::Result<()> {
    let provider_id = db::transaction(async move |tx| {
        authorize_workspace_owner(tx, workspace, user).await?;
        tx.query(
            "SELECT provider_domain_id FROM newsletter_domains WHERE id=$1 AND workspace_id=$2 AND provider='resend'",
        )
        .bind(id)
        .bind(workspace)
        .select_one()
        .await?
        .ok_or_else(|| laravel::abort(404))?
        .try_get::<String>("provider_domain_id")
    })
    .await?;
    let api_key = providers::resend_key(workspace)
        .await?
        .ok_or_else(|| laravel::abort(409))?;
    let provider = provider(api_key)?;
    let remote = if verify {
        provider.verify_domain(&provider_id).await?
    } else {
        provider.get_domain(&provider_id).await?
    };
    let records = records_json(&remote)?;
    db::transaction(async move |tx| {
        authorize_workspace_owner(tx, workspace, user).await?;
        tx.query("UPDATE newsletter_domains SET status=$1,records=$2,updated_at=$3 WHERE id=$4 AND workspace_id=$5 AND provider='resend' RETURNING id")
            .bind(remote.status)
            .bind(records)
            .bind(laravel::now().timestamp().as_second())
            .bind(id)
            .bind(workspace)
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        crate::outbox::enqueue(tx, &super::Changed { workspace_id: workspace, action: "newsletter_domain_refreshed" }).await?;
        Ok(())
    })
    .await
}

pub(crate) async fn delete(workspace: uuid::Uuid, user: uuid::Uuid, id: uuid::Uuid) -> laravel::Result<()> {
    let provider_id = db::transaction(async move |tx| {
        authorize_workspace_owner(tx, workspace, user).await?;
        if tx
            .query("SELECT id FROM newsletter_publication_senders WHERE domain_id=$1 AND workspace_id=$2")
            .bind(id)
            .bind(workspace)
            .select_one()
            .await?
            .is_some()
        {
            return Err(laravel::abort(409));
        }
        tx.query(
            "SELECT provider_domain_id FROM newsletter_domains WHERE id=$1 AND workspace_id=$2 AND provider='resend'",
        )
        .bind(id)
        .bind(workspace)
        .select_one()
        .await?
        .ok_or_else(|| laravel::abort(404))?
        .try_get::<String>("provider_domain_id")
    })
    .await?;
    let api_key = providers::resend_key(workspace)
        .await?
        .ok_or_else(|| laravel::abort(409))?;
    let provider = provider(api_key)?;
    provider.delete_domain(&provider_id).await?;
    db::transaction(async move |tx| {
        authorize_workspace_owner(tx, workspace, user).await?;
        tx.query("DELETE FROM newsletter_domains WHERE id=$1 AND workspace_id=$2 RETURNING id")
            .bind(id)
            .bind(workspace)
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        crate::outbox::enqueue(
            tx,
            &super::Changed {
                workspace_id: workspace,
                action: "newsletter_domain_deleted",
            },
        )
        .await?;
        Ok(())
    })
    .await
}
