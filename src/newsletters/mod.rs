use laravel::{
    db::{self, FromRow, Transaction},
    validation::Validate,
};
use serde::Serialize;

#[derive(Serialize)]
struct Changed {
    workspace_id: u64,
    action: &'static str,
}
impl crate::outbox::DomainEvent for Changed {
    const KIND: &str = "newsletters.changed.v1";
    fn stream_id(&self) -> String {
        format!("workspace:{}", self.workspace_id)
    }
}

#[derive(FromRow, Serialize)]
pub(crate) struct Subscriber {
    id: u64,
    email: String,
    consent_source: String,
    consented_at: i64,
    status: String,
}
#[derive(FromRow, Serialize)]
pub(crate) struct Campaign {
    id: u64,
    subject: String,
    body: String,
    revision: i64,
    state: String,
    sent: i64,
    pending: i64,
    uncertain: i64,
    suppressed: i64,
    failed: i64,
    updated_at: i64,
}

async fn authorize(tx: &mut Transaction<'_>, workspace: u64, user: u64) -> laravel::Result<()> {
    tx.query("SELECT w.id FROM workspaces w JOIN workspace_memberships m ON m.workspace_id=w.id WHERE w.id=$1 AND w.archived_at IS NULL AND m.user_id=$2 FOR UPDATE OF w,m")
        .bind(workspace).bind(user).select_one().await?.ok_or_else(||laravel::abort(404))?;
    Ok(())
}
// Lock before subscriber rows, even when neither the subscriber nor a suppression exists yet.
async fn lock_address(tx: &mut Transaction<'_>, email: &str) -> laravel::Result<()> {
    tx.query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(email)
        .statement()
        .await?;
    Ok(())
}

pub(crate) async fn list(
    workspace: u64,
    user: u64,
    subscribers_page: u32,
    campaigns_page: u32,
) -> laravel::Result<(Vec<Subscriber>, Vec<Campaign>)> {
    db::transaction(async move |tx| {
        authorize(tx,workspace,user).await?;
        let subscribers=tx.query("SELECT id,email,consent_source,consented_at,status FROM newsletter_subscribers WHERE workspace_id=$1 ORDER BY id DESC LIMIT 51 OFFSET $2").bind(workspace).bind(i64::from(subscribers_page)*50).select_as().await?;
        let campaigns=tx.query("SELECT c.id,c.subject,c.body,c.revision,c.state,c.updated_at,
            (SELECT COUNT(*) FROM newsletter_deliveries d WHERE d.campaign_id=c.id AND d.state='sent') AS sent,
            (SELECT COUNT(*) FROM newsletter_deliveries d WHERE d.campaign_id=c.id AND d.state IN ('pending','sending')) AS pending,
            (SELECT COUNT(*) FROM newsletter_deliveries d WHERE d.campaign_id=c.id AND d.state='uncertain') AS uncertain,
            (SELECT COUNT(*) FROM newsletter_deliveries d WHERE d.campaign_id=c.id AND d.state='suppressed') AS suppressed,
            (SELECT COUNT(*) FROM newsletter_deliveries d WHERE d.campaign_id=c.id AND d.state='failed') AS failed
            FROM newsletter_campaigns c WHERE c.workspace_id=$1 ORDER BY c.id DESC LIMIT 51 OFFSET $2").bind(workspace).bind(i64::from(campaigns_page)*50).select_as().await?;
        Ok((subscribers,campaigns))
    }).await
}
#[laravel::input]
#[validate(authenticated)]
pub(crate) struct NewSubscriber {
    email: String,
    consent_source: String,
    confirmed: bool,
}
#[derive(Validate)]
struct Email {
    #[validate(required, email, max_length(254))]
    email: String,
}
pub(crate) async fn subscribe(workspace: u64, user: u64, input: NewSubscriber) -> laravel::Result<()> {
    let email = input.email.trim().to_ascii_lowercase();
    let source = input.consent_source.trim();
    if !input.confirmed
        || source.is_empty()
        || source.chars().count() > 500
        || (Email { email: email.clone() }).validate().await.is_err()
    {
        return Err(laravel::abort(422));
    }
    db::transaction(async move |tx| {
        authorize(tx,workspace,user).await?;
        lock_address(tx,&email).await?;
        if tx.query("SELECT 1 FROM newsletter_global_suppressions WHERE email=$1").bind(&email).select_one().await?.is_some(){
            return Err(laravel::abort(409));
        }
        let row=tx.query("INSERT INTO newsletter_subscribers(workspace_id,email,consent_source,consented_at) VALUES($1,$2,$3,$4) ON CONFLICT(workspace_id,email) DO NOTHING RETURNING id")
            .bind(workspace).bind(email).bind(source).bind(laravel::now().timestamp().as_second()).select_one().await?;
        if row.is_none(){return Err(laravel::abort(409))}
        crate::outbox::enqueue(tx,&Changed{workspace_id:workspace,action:"subscriber_added"}).await?;
        Ok(())
    }).await
}
pub(crate) async fn suppress(workspace: u64, user: u64, id: u64) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        authorize(tx,workspace,user).await?;
        tx.query("UPDATE newsletter_subscribers SET status='unsubscribed',unsubscribed_at=COALESCE(unsubscribed_at,$1) WHERE id=$2 AND workspace_id=$3 RETURNING id")
            .bind(laravel::now().timestamp().as_second()).bind(id).bind(workspace).select_one().await?.ok_or_else(||laravel::abort(404))?;
        crate::outbox::enqueue(tx,&Changed{workspace_id:workspace,action:"subscriber_unsubscribed"}).await?;
        Ok(())
    }).await
}
#[laravel::input]
#[validate(authenticated)]
pub(crate) struct Draft {
    subject: String,
    body: String,
    revision: Option<i64>,
}
pub(crate) async fn save(workspace: u64, user: u64, id: Option<u64>, input: Draft) -> laravel::Result<()> {
    let subject = input.subject.trim();
    let body = input.body.trim();
    if subject.is_empty()
        || subject.chars().count() > 200
        || subject.chars().any(char::is_control)
        || body.is_empty()
        || body.len() > 100_000
    {
        return Err(laravel::abort(422));
    }
    db::transaction(async move |tx| {
        authorize(tx,workspace,user).await?;
        let now=laravel::now().timestamp().as_second();
        if let Some(id)=id {
            let row=tx.query("SELECT revision,state FROM newsletter_campaigns WHERE id=$1 AND workspace_id=$2 FOR UPDATE").bind(id).bind(workspace).select_one().await?.ok_or_else(||laravel::abort(404))?;
            if input.revision!=Some(row.try_get("revision")?) || row.try_get::<String>("state")?!="draft" {return Err(laravel::abort(409))}
            tx.query("UPDATE newsletter_campaigns SET subject=$1,body=$2,revision=revision+1,updated_at=$3 WHERE id=$4").bind(subject).bind(body).bind(now).bind(id).statement().await?;
        }else{
            tx.query("INSERT INTO newsletter_campaigns(workspace_id,subject,body,created_at,updated_at) VALUES($1,$2,$3,$4,$4)").bind(workspace).bind(subject).bind(body).bind(now).statement().await?;
        }
        crate::outbox::enqueue(tx,&Changed{workspace_id:workspace,action:"newsletter_draft_saved"}).await?;
        Ok(())
    }).await
}

pub mod unsubscribe;

pub(crate) mod public;

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct SendCampaign {
    revision: i64,
}
pub(crate) async fn queue_campaign(workspace: u64, user: u64, id: u64, input: SendCampaign) -> laravel::Result<()> {
    db::transaction(async move |tx|{
        authorize(tx,workspace,user).await?;
        let row=tx.query("UPDATE newsletter_campaigns SET state='queued',revision=revision+1 WHERE id=$1 AND workspace_id=$2 AND revision=$3 AND state='draft' RETURNING id")
            .bind(id).bind(workspace).bind(input.revision).select_one().await?;
        if row.is_none(){return Err(laravel::abort(409))}
        tx.query("INSERT INTO newsletter_deliveries(campaign_id,subscriber_id) SELECT $1,id FROM newsletter_subscribers WHERE workspace_id=$2 AND status='subscribed'")
            .bind(id).bind(workspace).statement().await?;
        crate::outbox::enqueue(tx,&Changed{workspace_id:workspace,action:"newsletter_campaign_queued"}).await?;
        Ok(())
    }).await
}

pub mod delivery;

pub(crate) mod webhook;

pub mod infrastructure;

pub mod ports;
