use laravel::{
    db::{self, FromRow, Transaction},
    validation::invalid,
};
use serde::Serialize;

#[derive(Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Sender {
    pub from_name: String,
    pub from_email: String,
    pub domain_id: uuid::Uuid,
    pub domain_name: String,
    pub domain_status: String,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct SenderInput {
    use_global: bool,
    from_name: Option<String>,
    from_email: Option<String>,
    domain_id: Option<uuid::Uuid>,
}

pub(crate) async fn get(tx: &mut Transaction<'_>, publication: uuid::Uuid) -> laravel::Result<Option<Sender>> {
    let rows = tx
        .query(
            "SELECT s.from_name,s.from_email,s.domain_id,d.domain_name,d.status AS domain_status
             FROM newsletter_publication_senders s JOIN newsletter_domains d
               ON d.id=s.domain_id AND d.workspace_id=s.workspace_id
             WHERE s.publication_id=$1",
        )
        .bind(publication)
        .select_as::<Sender>()
        .await?;
    Ok(rows.into_iter().next())
}

pub(crate) async fn save(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    publication: uuid::Uuid,
    input: SenderInput,
) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        super::authorize_owner(tx, workspace, user).await?;
        super::publications::resolve(tx, workspace, Some(publication)).await?;
        if input.use_global {
            tx.query("DELETE FROM newsletter_publication_senders WHERE publication_id=$1 AND workspace_id=$2")
                .bind(publication)
                .bind(workspace)
                .statement()
                .await?;
            crate::outbox::enqueue(tx, &super::Changed { workspace_id: workspace, action: "newsletter_sender_reset" }).await?;
            return Ok(());
        }

        let from_name = input.from_name.unwrap_or_default().trim().to_owned();
        let from_email = input.from_email.unwrap_or_default().trim().to_ascii_lowercase();
        let domain_id = input.domain_id.ok_or_else(|| laravel::abort(422))?;
        if from_name.is_empty() || from_name.chars().any(char::is_control) {
            invalid!(from_name => "Enter a valid sender name.");
        }
        let Some((local, email_domain)) = from_email.split_once('@') else {
            invalid!(from_email => "Enter a valid sender email address.");
        };
        if local.is_empty() || email_domain.is_empty() || !email_domain.contains('.') || from_email.len() > 254 {
            invalid!(from_email => "Enter a valid sender email address.");
        }
        let domain = tx
            .query("SELECT domain_name FROM newsletter_domains WHERE id=$1 AND workspace_id=$2 AND provider='resend' AND status='verified'")
            .bind(domain_id)
            .bind(workspace)
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(409))?;
        let verified_domain: String = domain.try_get("domain_name")?;
        if email_domain != verified_domain {
            invalid!(from_email => "The sender address must use the verified domain.");
        }
        let now = laravel::now().timestamp().as_second();
        tx.query(
            "INSERT INTO newsletter_publication_senders(publication_id,workspace_id,from_name,from_email,domain_id,updated_at)
             VALUES($1,$2,$3,$4,$5,$6) ON CONFLICT(publication_id) DO UPDATE
             SET workspace_id=excluded.workspace_id,from_name=excluded.from_name,from_email=excluded.from_email,
                 domain_id=excluded.domain_id,updated_at=excluded.updated_at",
        )
        .bind(publication)
        .bind(workspace)
        .bind(from_name)
        .bind(from_email)
        .bind(domain_id)
        .bind(now)
        .statement()
        .await?;
        crate::outbox::enqueue(tx, &super::Changed { workspace_id: workspace, action: "newsletter_sender_updated" }).await?;
        Ok(())
    })
    .await
}
