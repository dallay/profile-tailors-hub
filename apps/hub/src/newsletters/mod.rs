use laravel::{
    db::{self, FromRow, Transaction},
    validation::Validate,
};
use serde::Serialize;

use crate::workspaces::Role;

#[derive(Serialize)]
struct Changed {
    workspace_id: u64,
    action: &'static str,
}
impl crate::outbox::DomainEvent for Changed {
    const KIND: &str = "workspaces.changed.v1";
    fn stream_id(&self) -> String {
        format!("workspace:{}", self.workspace_id)
    }
}

pub async fn recover_outbox_events() -> laravel::Result<u64> {
    db::transaction(async move |tx| {
        let recovered = tx
            .query("UPDATE outbox_events SET kind='workspaces.changed.v1',attempts=0,failed_at=NULL,available_at=$1 WHERE kind='newsletters.changed.v1' AND dispatched_at IS NULL RETURNING id")
            .bind(laravel::now())
            .select_as::<i64>()
            .await?;
        Ok(recovered.len() as u64)
    })
    .await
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

#[derive(Serialize)]
pub(crate) struct Page<T> {
    data: Vec<T>,
    current_page: u64,
    previous_page_url: Option<String>,
    next_page_url: Option<String>,
}

const PAGE_SIZE: i64 = 50;
const MAX_PAGE: u64 = (i64::MAX / PAGE_SIZE) as u64;

fn page<T>(
    mut data: Vec<T>,
    current_page: u64,
    previous_page_url: Option<String>,
    next_page_url: Option<String>,
) -> Page<T> {
    data.truncate(PAGE_SIZE as usize);
    Page {
        data,
        current_page,
        previous_page_url,
        next_page_url,
    }
}

fn page_url(workspace: u64, subscribers_page: u64, campaigns_page: u64, tab: &str) -> String {
    format!("/w/{workspace}/newsletters?subscribers_page={subscribers_page}&campaigns_page={campaigns_page}&tab={tab}")
}

pub(crate) fn list_url(workspace: u64, subscribers_page: u64, campaigns_page: u64, tab: &str) -> String {
    let tab = if tab == "subscribers" {
        "subscribers"
    } else {
        "campaigns"
    };
    page_url(
        workspace,
        subscribers_page.clamp(1, MAX_PAGE),
        campaigns_page.clamp(1, MAX_PAGE),
        tab,
    )
}

async fn authorize(tx: &mut Transaction<'_>, workspace: u64, user: u64) -> laravel::Result<Role> {
    let row = tx
        .query("SELECT m.role FROM workspaces w JOIN workspace_memberships m ON m.workspace_id=w.id WHERE w.id=$1 AND w.archived_at IS NULL AND m.user_id=$2 FOR UPDATE OF w,m")
        .bind(workspace)
        .bind(user)
        .select_one()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    match row.try_get::<String>("role")?.as_str() {
        "owner" => Ok(Role::Owner),
        "member" => Ok(Role::Member),
        _ => Err(laravel::abort(500)),
    }
}

/// Sending to the subscriber list and suppressing a subscriber are owner actions, because both
/// act on every contact of the workspace from its own sending identity.
async fn authorize_owner(tx: &mut Transaction<'_>, workspace: u64, user: u64) -> laravel::Result<()> {
    let row = tx
        .query("SELECT m.role FROM workspaces w JOIN workspace_memberships m ON m.workspace_id=w.id WHERE w.id=$1 AND w.archived_at IS NULL AND m.user_id=$2 FOR UPDATE OF w,m")
        .bind(workspace)
        .bind(user)
        .select_one()
        .await?;
    let Some(row) = row else {
        return Err(laravel::abort(404));
    };
    let role = match row.try_get::<String>("role")?.as_str() {
        "owner" => Role::Owner,
        "member" => Role::Member,
        _ => return Err(laravel::abort(500)),
    };
    if role != Role::Owner {
        return Err(laravel::abort(403));
    }
    Ok(())
}
pub(crate) async fn lock_address(tx: &mut Transaction<'_>, email: &str) -> laravel::Result<()> {
    tx.query("SELECT pg_advisory_xact_lock(hashtextextended('newsletter-address:' || $1,0))")
        .bind(email)
        .select_one()
        .await?;
    Ok(())
}
pub(crate) async fn list(
    workspace: u64,
    user: u64,
    subscribers_page: u64,
    campaigns_page: u64,
) -> laravel::Result<(Option<Page<Subscriber>>, Page<Campaign>)> {
    db::transaction(async move |tx| {
        let role = authorize(tx, workspace, user).await?;
        let subscribers_page = subscribers_page.clamp(1, MAX_PAGE);
        let campaigns_page = campaigns_page.clamp(1, MAX_PAGE);
        let subscribers = if role == Role::Owner {
            let subscriber_rows = tx
                .query("SELECT id,email,consent_source,consented_at,status FROM newsletter_subscribers WHERE workspace_id=$1 ORDER BY id DESC LIMIT $2 OFFSET $3")
                .bind(workspace)
                .bind(PAGE_SIZE + 1)
                .bind(((subscribers_page - 1) as i64) * PAGE_SIZE)
                .select_as::<Subscriber>()
                .await?;
            let subscriber_has_more = subscriber_rows.len() > PAGE_SIZE as usize;
            Some(page(
                subscriber_rows,
                subscribers_page,
                (subscribers_page > 1).then(|| page_url(workspace, subscribers_page - 1, campaigns_page, "subscribers")),
                subscriber_has_more.then(|| page_url(workspace, subscribers_page + 1, campaigns_page, "subscribers")),
            ))
        } else {
            None
        };
        let campaign_rows = tx
            .query("SELECT c.id,c.subject,c.body,c.revision,c.state,c.updated_at,
            (SELECT COUNT(*) FROM newsletter_deliveries d WHERE d.campaign_id=c.id AND d.state='sent') AS sent,
            (SELECT COUNT(*) FROM newsletter_deliveries d WHERE d.campaign_id=c.id AND d.state IN ('pending','sending')) AS pending,
            (SELECT COUNT(*) FROM newsletter_deliveries d WHERE d.campaign_id=c.id AND d.state='uncertain') AS uncertain,
            (SELECT COUNT(*) FROM newsletter_deliveries d WHERE d.campaign_id=c.id AND d.state='suppressed') AS suppressed,
            (SELECT COUNT(*) FROM newsletter_deliveries d WHERE d.campaign_id=c.id AND d.state='failed') AS failed
            FROM newsletter_campaigns c WHERE c.workspace_id=$1 ORDER BY c.id DESC LIMIT $2 OFFSET $3")
            .bind(workspace)
            .bind(PAGE_SIZE + 1)
            .bind(((campaigns_page - 1) as i64) * PAGE_SIZE)
            .select_as::<Campaign>()
            .await?;
        let campaign_has_more = campaign_rows.len() > PAGE_SIZE as usize;
        let campaigns = page(
            campaign_rows,
            campaigns_page,
            (campaigns_page > 1).then(|| page_url(workspace, subscribers_page, campaigns_page - 1, "campaigns")),
            campaign_has_more.then(|| page_url(workspace, subscribers_page, campaigns_page + 1, "campaigns")),
        );
        Ok((subscribers, campaigns))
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
        authorize(tx, workspace, user).await?;
        lock_address(tx, &email).await?;
        if tx.query("SELECT 1 FROM newsletter_global_suppressions WHERE email=$1")
            .bind(&email)
            .select_one()
            .await?
            .is_some()
        {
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
        authorize_owner(tx,workspace,user).await?;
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
        authorize_owner(tx,workspace,user).await?;
        let row=tx.query("UPDATE newsletter_campaigns SET state='queued',revision=revision+1 WHERE id=$1 AND workspace_id=$2 AND revision=$3 AND state='draft' RETURNING id")
            .bind(id).bind(workspace).bind(input.revision).select_one().await?;
        if row.is_none(){return Err(laravel::abort(409))}
        tx.query("INSERT INTO newsletter_deliveries(campaign_id,subscriber_id) SELECT $1,s.id FROM newsletter_subscribers s WHERE s.workspace_id=$2 AND s.status='subscribed' AND NOT EXISTS (SELECT 1 FROM newsletter_global_suppressions g WHERE g.email=s.email)")
            .bind(id).bind(workspace).statement().await?;
        crate::outbox::enqueue(tx,&Changed{workspace_id:workspace,action:"newsletter_campaign_queued"}).await?;
        Ok(())
    }).await
}

pub mod delivery;

pub(crate) mod webhook;

pub mod infrastructure;

pub mod operations;

pub mod ports;

pub mod reconciliation;
