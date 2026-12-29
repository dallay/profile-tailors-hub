use laravel::{
    db::{self, FromRow, Transaction},
    validation::invalid,
};
use serde::Serialize;

#[derive(Clone, Default, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ResendAccount {
    pub configured: bool,
    pub key_last_four: Option<String>,
    pub domain_count: i64,
    pub has_sender_override: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct ResendKeyInput {
    #[validate(required, max_length(512))]
    api_key: String,
}

async fn authorize_owner(tx: &mut Transaction<'_>, workspace: uuid::Uuid, user: uuid::Uuid) -> laravel::Result<()> {
    let row = tx
        .query("SELECT m.role FROM workspaces w JOIN workspace_memberships m ON m.workspace_id=w.id WHERE w.id=$1 AND w.archived_at IS NULL AND m.user_id=$2 FOR UPDATE OF w,m")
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

pub(crate) async fn resend_status(tx: &mut Transaction<'_>, workspace: uuid::Uuid) -> laravel::Result<ResendAccount> {
    let row = tx
        .query(
            "SELECT key_last_four,
                (SELECT COUNT(*) FROM newsletter_domains d WHERE d.workspace_id=$1) AS domain_count,
                EXISTS(SELECT 1 FROM newsletter_publication_senders s WHERE s.workspace_id=$1) AS has_sender_override
                FROM newsletter_provider_accounts WHERE workspace_id=$1 AND provider='resend'",
        )
        .bind(workspace)
        .select_one()
        .await?;
    Ok(match row {
        Some(row) => ResendAccount {
            configured: true,
            key_last_four: Some(row.try_get("key_last_four")?),
            domain_count: row.try_get("domain_count")?,
            has_sender_override: row.try_get("has_sender_override")?,
        },
        None => ResendAccount {
            configured: false,
            key_last_four: None,
            domain_count: 0,
            has_sender_override: false,
        },
    })
}

pub(crate) async fn resend_key(workspace: uuid::Uuid) -> laravel::Result<Option<String>> {
    let row = db::table("newsletter_provider_accounts")
        .filter(laravel::db::col("workspace_id").eq(workspace))
        .filter(laravel::db::col("provider").eq("resend"))
        .value::<String>("encrypted_key")
        .await?;
    row.map(|encrypted| laravel::crypt::decrypt_string(&encrypted))
        .transpose()
}

pub(crate) async fn resend_configured(workspace: uuid::Uuid) -> laravel::Result<bool> {
    db::table("newsletter_provider_accounts")
        .filter(laravel::db::col("workspace_id").eq(workspace))
        .filter(laravel::db::col("provider").eq("resend"))
        .exists()
        .await
}

pub(crate) async fn store_resend_key(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    input: ResendKeyInput,
) -> laravel::Result<()> {
    let api_key = input.api_key.trim();
    if api_key.is_empty() || api_key.chars().any(char::is_control) {
        invalid!(api_key => "Enter a valid Resend API key.");
    }
    let encrypted_key = laravel::crypt::encrypt_string(api_key)?;
    let new_api_key = api_key.to_owned();
    let key_last_four = api_key
        .chars()
        .rev()
        .take(4)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<String>();
    db::transaction(async move |tx| {
        authorize_owner(tx, workspace, user).await?;
        if let Some(existing) = tx
            .query("SELECT encrypted_key FROM newsletter_provider_accounts WHERE workspace_id=$1 AND provider='resend' FOR UPDATE")
            .bind(workspace)
            .select_one()
            .await?
        {
            let encrypted: String = existing.try_get("encrypted_key")?;
            let previous = laravel::crypt::decrypt_string(&encrypted)?;
            if previous != new_api_key {
                let has_domains = tx
                    .query("SELECT 1 FROM newsletter_domains WHERE workspace_id=$1 LIMIT 1")
                    .bind(workspace)
                    .select_one()
                    .await?
                    .is_some();
                let has_senders = tx
                    .query("SELECT 1 FROM newsletter_publication_senders WHERE workspace_id=$1 LIMIT 1")
                    .bind(workspace)
                    .select_one()
                    .await?
                    .is_some();
                if has_domains || has_senders {
                    return Err(laravel::abort(409));
                }
            }
        }
        let now = laravel::now().timestamp().as_second();
        tx.query(
            "INSERT INTO newsletter_provider_accounts(workspace_id,provider,encrypted_key,key_last_four,created_at,updated_at)
             VALUES($1,'resend',$2,$3,$4,$4) ON CONFLICT(workspace_id,provider) DO UPDATE
             SET encrypted_key=excluded.encrypted_key,key_last_four=excluded.key_last_four,updated_at=excluded.updated_at",
        )
        .bind(workspace)
        .bind(encrypted_key)
        .bind(key_last_four)
        .bind(now)
        .statement()
        .await?;
        crate::outbox::enqueue(tx, &super::Changed { workspace_id: workspace, action: "newsletter_resend_key_saved" }).await?;
        Ok(())
    })
    .await
}

pub(crate) async fn delete_resend_key(workspace: uuid::Uuid, user: uuid::Uuid) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        authorize_owner(tx, workspace, user).await?;
        let has_dependencies = tx
            .query(
                "SELECT 1 FROM newsletter_domains WHERE workspace_id=$1
                 UNION ALL SELECT 1 FROM newsletter_publication_senders WHERE workspace_id=$1 LIMIT 1",
            )
            .bind(workspace)
            .select_one()
            .await?
            .is_some();
        if has_dependencies {
            return Err(laravel::abort(409));
        }
        tx.query("DELETE FROM newsletter_provider_accounts WHERE workspace_id=$1 AND provider='resend'")
            .bind(workspace)
            .statement()
            .await?;
        crate::outbox::enqueue(
            tx,
            &super::Changed {
                workspace_id: workspace,
                action: "newsletter_resend_key_deleted",
            },
        )
        .await?;
        Ok(())
    })
    .await
}
