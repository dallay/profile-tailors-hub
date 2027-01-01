use laravel::{
    db::{self, FromRow, Transaction},
    validation::Validate,
};
use serde::Serialize;

use crate::workspaces::Role;

#[derive(Serialize)]
struct Changed {
    workspace_id: uuid::Uuid,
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
    id: uuid::Uuid,
    email: String,
    consent_source: String,
    consented_at: i64,
    status: String,
    referral_code: String,
    referral_count: i64,
}
#[derive(FromRow)]
struct CampaignSummaryRow {
    id: uuid::Uuid,
    subject: String,
    body_format: String,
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
pub(crate) struct Campaign {
    id: uuid::Uuid,
    subject: String,
    body: String,
    body_format: String,
    #[serde(serialize_with = "content::serialize_stored")]
    body_document: Option<String>,
    revision: i64,
    state: String,
    sent: i64,
    pending: i64,
    uncertain: i64,
    suppressed: i64,
    failed: i64,
    updated_at: i64,
}

impl From<CampaignSummaryRow> for Campaign {
    fn from(row: CampaignSummaryRow) -> Self {
        Self {
            id: row.id,
            subject: row.subject,
            body: String::new(),
            body_format: row.body_format,
            body_document: None,
            revision: row.revision,
            state: row.state,
            sent: row.sent,
            pending: row.pending,
            uncertain: row.uncertain,
            suppressed: row.suppressed,
            failed: row.failed,
            updated_at: row.updated_at,
        }
    }
}

/// Editable content of a single campaign loaded on demand when selected in the composer.
#[derive(FromRow, Serialize)]
pub(crate) struct CampaignContent {
    id: uuid::Uuid,
    subject: String,
    body: String,
    body_format: String,
    #[serde(serialize_with = "content::serialize_stored")]
    body_document: Option<String>,
    revision: i64,
    state: String,
}

#[derive(FromRow)]
pub(crate) struct OverviewDraft {
    pub id: uuid::Uuid,
    pub subject: String,
}

pub(crate) struct Overview {
    pub drafts: Vec<OverviewDraft>,
    pub campaign_count: i64,
    pub sent_deliveries: i64,
    pub failed_deliveries: i64,
    pub uncertain_deliveries: i64,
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

fn page_url(
    workspace: uuid::Uuid,
    publication: uuid::Uuid,
    segment_id: Option<uuid::Uuid>,
    subscribers_page: u64,
    campaigns_page: u64,
    tab: &str,
) -> String {
    let segment = segment_id.map(|id| format!("&segmentId={id}")).unwrap_or_default();
    format!(
        "/w/{workspace}/newsletters?publicationId={publication}{segment}&subscribers_page={subscribers_page}&campaigns_page={campaigns_page}&tab={tab}"
    )
}

pub(crate) fn list_url(
    workspace: uuid::Uuid,
    publication: Option<uuid::Uuid>,
    segment_id: Option<uuid::Uuid>,
    subscribers_page: u64,
    campaigns_page: u64,
    tab: &str,
) -> String {
    let publication = publication.map(|id| format!("publicationId={id}&")).unwrap_or_default();
    let segment = segment_id.map(|id| format!("segmentId={id}&")).unwrap_or_default();
    let subscribers_page = subscribers_page.clamp(1, MAX_PAGE);
    let campaigns_page = campaigns_page.clamp(1, MAX_PAGE);
    let tab = match tab {
        "subscribers" | "templates" | "segments" | "forms" | "drafts" | "issues" | "workflows" | "sequences"
        | "pages" | "appearance" | "recommendations" | "referrals" | "sending" | "domains" => tab,
        "campaigns" => "issues",
        _ => "issues",
    };
    format!(
        "/w/{workspace}/newsletters?{publication}{segment}subscribers_page={subscribers_page}&campaigns_page={campaigns_page}&tab={tab}"
    )
}

// Workspace mutations take exclusive locks first. A shared lock lets concurrent readers
// coexist while membership removal, archive, and sender changes still wait for active reads.
async fn authorize_read(tx: &mut Transaction<'_>, workspace: uuid::Uuid, user: uuid::Uuid) -> laravel::Result<Role> {
    crate::workspaces::access::role(tx, workspace, user, crate::workspaces::access::Lock::Shared).await
}

async fn authorize(tx: &mut Transaction<'_>, workspace: uuid::Uuid, user: uuid::Uuid) -> laravel::Result<Role> {
    crate::workspaces::access::role(tx, workspace, user, crate::workspaces::access::Lock::Exclusive).await
}

/// Sending to the subscriber list and suppressing a subscriber are owner actions, because both
/// act on every contact of the workspace from its own sending identity.
async fn authorize_owner(tx: &mut Transaction<'_>, workspace: uuid::Uuid, user: uuid::Uuid) -> laravel::Result<()> {
    if authorize(tx, workspace, user).await? != Role::Owner {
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

pub(crate) async fn lock_addresses(tx: &mut Transaction<'_>, emails: &[String]) -> laravel::Result<()> {
    if emails.is_empty() {
        return Ok(());
    }
    let emails_json = serde_json::to_string(emails).map_err(|_| laravel::abort(500))?;
    tx.query(
        "SELECT pg_advisory_xact_lock(hashtextextended('newsletter-address:' || e, 0))
         FROM (SELECT DISTINCT e FROM jsonb_array_elements_text($1::jsonb) AS t(e) ORDER BY e) AS sorted",
    )
    .bind(&emails_json)
    .statement()
    .await?;
    Ok(())
}

pub(crate) async fn overview(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    user: uuid::Uuid,
) -> laravel::Result<Overview> {
    authorize_read(tx, workspace, user).await?;
    let drafts = tx
        .query(
            "SELECT id,subject FROM newsletter_campaigns
             WHERE workspace_id=$1 AND state='draft' ORDER BY updated_at DESC,id DESC LIMIT 5",
        )
        .bind(workspace)
        .select_as::<OverviewDraft>()
        .await?;
    let counts = tx
        .query(
            "SELECT (SELECT COUNT(*) FROM newsletter_campaigns WHERE workspace_id=$1) AS campaign_count,
             COUNT(*) FILTER (WHERE d.state='sent') AS sent_deliveries,
             COUNT(*) FILTER (WHERE d.state='failed') AS failed_deliveries,
             COUNT(*) FILTER (WHERE d.state='uncertain') AS uncertain_deliveries
             FROM newsletter_campaigns c LEFT JOIN newsletter_deliveries d ON d.campaign_id=c.id
             WHERE c.workspace_id=$1",
        )
        .bind(workspace)
        .select_one()
        .await?
        .ok_or_else(|| laravel::abort(500))?;
    Ok(Overview {
        drafts,
        campaign_count: counts.try_get("campaign_count")?,
        sent_deliveries: counts.try_get("sent_deliveries")?,
        failed_deliveries: counts.try_get("failed_deliveries")?,
        uncertain_deliveries: counts.try_get("uncertain_deliveries")?,
    })
}
#[derive(Serialize)]
pub(crate) struct DeliveryCounts {
    sent: i64,
    pending: i64,
    uncertain: i64,
    suppressed: i64,
    failed: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CampaignDetail {
    id: uuid::Uuid,
    subject: String,
    body: String,
    format: String,
    document: Option<serde_json::Value>,
    preview: Preview,
    state: String,
    revision: i64,
    created_at: i64,
    updated_at: i64,
    deliveries: DeliveryCounts,
    confirmation: Option<Confirmation>,
}

/// What the owner confirmed when the issue was sent; absent for drafts and for issues sent
/// before confirmations were recorded.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Confirmation {
    at: i64,
    by: Option<String>,
    revision: i64,
    recipients: i32,
    sender_name: Option<String>,
    sender_email: Option<String>,
}

/// What a reader of the issue gets. Email HTML exists only for a block document; a plain-text
/// issue is sent and shown as its text. `bytes` is the size of the larger of the two.
#[derive(Serialize)]
pub(crate) struct Preview {
    text: String,
    html: Option<String>,
    bytes: usize,
}

/// One issue of the workspace, read under its own publication. Any member may read it, as the
/// issue lists already show it to members; a `requested` publication that is not its own is a 404.
pub(crate) async fn campaign(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    id: uuid::Uuid,
    requested: Option<uuid::Uuid>,
) -> laravel::Result<(
    Vec<publications::Publication>,
    publications::Publication,
    CampaignDetail,
)> {
    db::transaction(async move |tx| {
        authorize_read(tx, workspace, user).await?;
        detail(tx, workspace, id, requested).await
    })
    .await
}

/// The review of a draft before sending; only a draft has one.
pub(crate) async fn campaign_review(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    id: uuid::Uuid,
    requested: Option<uuid::Uuid>,
) -> laravel::Result<(
    Vec<publications::Publication>,
    publications::Publication,
    CampaignDetail,
    review::Review,
)> {
    db::transaction(async move |tx| {
        let role = authorize_read(tx, workspace, user).await?;
        let (publications, publication, detail) = detail(tx, workspace, id, requested).await?;
        if detail.state != "draft" {
            return Err(laravel::abort(404));
        }
        let subject = review::Subject {
            reviewer: user,
            owner: role == Role::Owner,
            workspace,
            publication: publication.id,
            campaign: id,
            revision: detail.revision,
        };
        let review = review::review(tx, &subject, detail.preview.bytes).await?;
        Ok((publications, publication, detail, review))
    })
    .await
}

async fn detail(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    id: uuid::Uuid,
    requested: Option<uuid::Uuid>,
) -> laravel::Result<(
    Vec<publications::Publication>,
    publications::Publication,
    CampaignDetail,
)> {
    let row = tx
            .query(
                "WITH delivery_counts AS (
                     SELECT d.campaign_id,
                            COUNT(*) FILTER (WHERE d.state='sent') AS sent,
                            COUNT(*) FILTER (WHERE d.state IN ('pending','sending')) AS pending,
                            COUNT(*) FILTER (WHERE d.state='uncertain') AS uncertain,
                            COUNT(*) FILTER (WHERE d.state='suppressed') AS suppressed,
                            COUNT(*) FILTER (WHERE d.state='failed') AS failed
                     FROM newsletter_deliveries d
                     WHERE d.campaign_id=$1
                     GROUP BY d.campaign_id
                 )
                 SELECT c.id,c.subject,c.body,c.body_format,c.body_document::text AS body_document,c.state,c.revision,c.created_at,c.updated_at,p.id AS publication_id,
                        c.confirmed_at,u.name AS confirmed_by,c.confirmed_revision,c.recipient_count,c.sender_from_name,c.sender_from_email,
                        COALESCE(d.sent,0) AS sent,
                        COALESCE(d.pending,0) AS pending,
                        COALESCE(d.uncertain,0) AS uncertain,
                        COALESCE(d.suppressed,0) AS suppressed,
                        COALESCE(d.failed,0) AS failed
                 FROM newsletter_campaigns c
                 JOIN newsletter_publications p ON p.id=c.publication_id AND p.workspace_id=c.workspace_id
                 LEFT JOIN users u ON u.id=c.confirmed_by
                 LEFT JOIN delivery_counts d ON d.campaign_id=c.id
                 WHERE c.id=$1 AND c.workspace_id=$2 AND c.is_automation=false",
            )
            .bind(id)
            .bind(workspace)
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
    let publication_id: uuid::Uuid = row.try_get("publication_id")?;
    if requested.is_some_and(|requested| requested != publication_id) {
        return Err(laravel::abort(404));
    }
    let (publications, publication) = publications::select(tx, workspace, Some(publication_id)).await?;
    let subject: String = row.try_get("subject")?;
    let body: String = row.try_get("body")?;
    let stored: Option<String> = row.try_get("body_document")?;
    let (document, html) = match stored.as_deref() {
        Some(text) => (
            Some(serde_json::from_str(text)?),
            Some(content::stored(text)?.html(&subject, publication.language.as_deref())),
        ),
        None => (None, None),
    };
    let preview = Preview {
        bytes: html.as_ref().map_or(body.len(), String::len),
        text: body.clone(),
        html,
    };
    let confirmation = match row.try_get::<Option<i64>>("confirmed_at")? {
        Some(at) => Some(Confirmation {
            at,
            by: row.try_get("confirmed_by")?,
            revision: row.try_get::<Option<i64>>("confirmed_revision")?.unwrap_or_default(),
            recipients: row.try_get::<Option<i32>>("recipient_count")?.unwrap_or_default(),
            sender_name: row.try_get("sender_from_name")?,
            sender_email: row.try_get("sender_from_email")?,
        }),
        None => None,
    };
    let detail = CampaignDetail {
        id: row.try_get("id")?,
        subject,
        body,
        format: row.try_get("body_format")?,
        document,
        preview,
        state: row.try_get("state")?,
        revision: row.try_get("revision")?,
        created_at: row.try_get("created_at")?,
        updated_at: row.try_get("updated_at")?,
        deliveries: DeliveryCounts {
            sent: row.try_get("sent")?,
            pending: row.try_get("pending")?,
            uncertain: row.try_get("uncertain")?,
            suppressed: row.try_get("suppressed")?,
            failed: row.try_get("failed")?,
        },
        confirmation,
    };
    Ok((publications, publication, detail))
}

/// Loads one campaign's editable body and block document on demand with workspace and publication authorization.
pub(crate) async fn campaign_content(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    id: uuid::Uuid,
    publication_id: Option<uuid::Uuid>,
) -> laravel::Result<CampaignContent> {
    db::transaction(async move |tx| {
        authorize(tx, workspace, user).await?;
        let publication = publications::resolve(tx, workspace, publication_id).await?;
        tx.query(
            "SELECT c.id,c.subject,c.body,c.body_format,c.body_document::text AS body_document,c.revision,c.state
             FROM newsletter_campaigns c
             WHERE c.id=$1 AND c.workspace_id=$2 AND c.publication_id=$3 AND c.is_automation=false",
        )
        .bind(id)
        .bind(workspace)
        .bind(publication.id)
        .select_one_as::<CampaignContent>()
        .await?
        .ok_or_else(|| laravel::abort(404))
    })
    .await
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum NewsletterTab {
    Overview,
    Issues,
    Drafts,
    Templates,
    Subscribers,
    Segments,
    Forms,
    Workflows,
    Sequences,
    Pages,
    Appearance,
    Recommendations,
    Referrals,
    Sending,
    Domains,
    Analytics,
    Deliverability,
}

impl NewsletterTab {
    fn from_query(tab: &str) -> Self {
        match tab {
            "overview" => Self::Overview,
            "issues" | "campaigns" => Self::Issues,
            "drafts" => Self::Drafts,
            "templates" => Self::Templates,
            "subscribers" => Self::Subscribers,
            "segments" => Self::Segments,
            "forms" => Self::Forms,
            "workflows" => Self::Workflows,
            "sequences" => Self::Sequences,
            "pages" => Self::Pages,
            "appearance" => Self::Appearance,
            "recommendations" => Self::Recommendations,
            "referrals" => Self::Referrals,
            "sending" => Self::Sending,
            "domains" => Self::Domains,
            "analytics" => Self::Analytics,
            "deliverability" => Self::Deliverability,
            _ => Self::Overview,
        }
    }
}

pub(crate) struct ListInput<'a> {
    pub workspace: uuid::Uuid,
    pub user: uuid::Uuid,
    pub publication_id: Option<uuid::Uuid>,
    pub segment_id: Option<uuid::Uuid>,
    pub sequence_id: Option<uuid::Uuid>,
    pub tab: &'a str,
    pub subscribers_page: u64,
    pub campaigns_page: u64,
}

pub(crate) async fn list(
    input: ListInput<'_>,
) -> laravel::Result<(
    Vec<publications::Publication>,
    publications::Publication,
    Option<segments::Segment>,
    Option<Page<Subscriber>>,
    Page<Campaign>,
    Vec<templates::Template>,
    Vec<segments::Segment>,
    Vec<sequences::Sequence>,
    Option<sequences::Sequence>,
    Vec<sequences::Step>,
    Vec<sequences::Run>,
    Vec<recommendations::Recommendation>,
    providers::ResendAccount,
    analytics::Analytics,
    analytics::Deliverability,
    Vec<domains::Domain>,
    Option<senders::Sender>,
    Vec<imports::ImportJob>,
)> {
    let ListInput {
        workspace,
        user,
        publication_id,
        segment_id,
        sequence_id,
        tab,
        subscribers_page,
        campaigns_page,
    } = input;
    let active_tab = NewsletterTab::from_query(tab);
    db::transaction(async move |tx| {
        let role = authorize_read(tx, workspace, user).await?;
        let (publications, active_publication) = publications::select(tx, workspace, publication_id).await?;
        let subscribers_page = subscribers_page.clamp(1, MAX_PAGE);
        let campaigns_page = campaigns_page.clamp(1, MAX_PAGE);
        let mut active_segment = None;
        let mut subscribers = (role == Role::Owner).then(|| page(Vec::new(), subscribers_page, None, None));
        let mut campaigns = page(Vec::new(), campaigns_page, None, None);
        let mut templates = Vec::new();
        let mut segments = Vec::new();
        let mut sequence_items = Vec::new();
        let mut active_sequence = None;
        let mut sequence_steps = Vec::new();
        let mut sequence_runs = Vec::new();
        let mut recommendations = Vec::new();
        let mut resend_account = providers::ResendAccount::default();
        let mut analytics = analytics::Analytics::default();
        let mut deliverability = analytics::Deliverability::default();
        let mut domains = Vec::new();
        let mut sender = None;
        let mut subscriber_imports = Vec::new();

        match active_tab {
            NewsletterTab::Overview => {
                (analytics, deliverability) = analytics::summarize(tx, active_publication.id).await?;
                sender = senders::get(tx, active_publication.id).await?;
                templates = templates::exists_stub(tx, active_publication.id).await?;
            }
            NewsletterTab::Issues | NewsletterTab::Drafts => {
                let campaign_filter = if active_tab == NewsletterTab::Drafts {
                    "drafts"
                } else {
                    "issues"
                };
                let campaign_rows: Vec<Campaign> = tx
                    .query(
                        "WITH page_campaigns AS (
                             SELECT c.id,c.subject,c.body_format,c.revision,c.state,c.updated_at
                             FROM newsletter_campaigns c
                             WHERE c.workspace_id=$1 AND c.publication_id=$2 AND c.is_automation=false
                               AND (($3='issues' AND c.state<>'draft') OR ($3='drafts' AND c.state='draft'))
                             ORDER BY c.id DESC
                             LIMIT $4 OFFSET $5
                         ),
                         delivery_counts AS (
                             SELECT d.campaign_id,
                                    COUNT(*) FILTER (WHERE d.state='sent') AS sent,
                                    COUNT(*) FILTER (WHERE d.state IN ('pending','sending')) AS pending,
                                    COUNT(*) FILTER (WHERE d.state='uncertain') AS uncertain,
                                    COUNT(*) FILTER (WHERE d.state='suppressed') AS suppressed,
                                    COUNT(*) FILTER (WHERE d.state='failed') AS failed
                             FROM newsletter_deliveries d
                             JOIN page_campaigns pc ON pc.id=d.campaign_id
                             WHERE d.publication_id=$2
                             GROUP BY d.campaign_id
                         )
                         SELECT c.id,c.subject,c.body_format,c.revision,c.state,c.updated_at,
                                COALESCE(d.sent,0) AS sent,
                                COALESCE(d.pending,0) AS pending,
                                COALESCE(d.uncertain,0) AS uncertain,
                                COALESCE(d.suppressed,0) AS suppressed,
                                COALESCE(d.failed,0) AS failed
                         FROM page_campaigns c
                         LEFT JOIN delivery_counts d ON d.campaign_id=c.id
                         ORDER BY c.id DESC",
                    )
                    .bind(workspace)
                    .bind(active_publication.id)
                    .bind(campaign_filter)
                    .bind(PAGE_SIZE + 1)
                    .bind(((campaigns_page - 1) as i64) * PAGE_SIZE)
                    .select_as::<CampaignSummaryRow>()
                    .await?
                    .into_iter()
                    .map(Campaign::from)
                    .collect();
                let campaign_has_more = campaign_rows.len() > PAGE_SIZE as usize;
                campaigns = page(
                    campaign_rows,
                    campaigns_page,
                    (campaigns_page > 1).then(|| {
                        page_url(
                            workspace,
                            active_publication.id,
                            segment_id,
                            subscribers_page,
                            campaigns_page - 1,
                            campaign_filter,
                        )
                    }),
                    campaign_has_more.then(|| {
                        page_url(
                            workspace,
                            active_publication.id,
                            segment_id,
                            subscribers_page,
                            campaigns_page + 1,
                            campaign_filter,
                        )
                    }),
                );
            }
            NewsletterTab::Templates => {
                templates = templates::list_previews(tx, active_publication.id).await?;
            }
            NewsletterTab::Subscribers => {
                active_segment = if let Some(id) = segment_id {
                    if role != Role::Owner {
                        return Err(laravel::abort(404));
                    }
                    Some(
                        segments::find(tx, active_publication.id, id)
                            .await?
                            .ok_or_else(|| laravel::abort(404))?,
                    )
                } else {
                    None
                };
                if role == Role::Owner {
                    let segment_status = active_segment.as_ref().and_then(|segment| segment.status.clone());
                    let segment_consent_source = active_segment
                        .as_ref()
                        .and_then(|segment| segment.consent_source.clone());
                    let subscriber_rows = tx
                        .query(
                            "SELECT s.id,s.email,s.consent_source,s.consented_at,s.status,s.referral_code,
                             (SELECT COUNT(*) FROM newsletter_subscribers r WHERE r.referred_by=s.id AND r.publication_id=s.publication_id AND r.status='subscribed') AS referral_count
                             FROM newsletter_subscribers s WHERE s.publication_id=$1
                             AND ($2::text IS NULL OR s.status=$2) AND ($3::text IS NULL OR s.consent_source=$3)
                             ORDER BY s.id DESC LIMIT $4 OFFSET $5",
                        )
                        .bind(active_publication.id)
                        .bind(segment_status)
                        .bind(segment_consent_source)
                        .bind(PAGE_SIZE + 1)
                        .bind(((subscribers_page - 1) as i64) * PAGE_SIZE)
                        .select_as::<Subscriber>()
                        .await?;
                    let subscriber_has_more = subscriber_rows.len() > PAGE_SIZE as usize;
                    subscribers = Some(page(
                        subscriber_rows,
                        subscribers_page,
                        (subscribers_page > 1).then(|| {
                            page_url(
                                workspace,
                                active_publication.id,
                                segment_id,
                                subscribers_page - 1,
                                campaigns_page,
                                "subscribers",
                            )
                        }),
                        subscriber_has_more.then(|| {
                            page_url(
                                workspace,
                                active_publication.id,
                                segment_id,
                                subscribers_page + 1,
                                campaigns_page,
                                "subscribers",
                            )
                        }),
                    ));
                    subscriber_imports = imports::list_for_publication(tx, active_publication.id).await?;
                }
            }
            NewsletterTab::Segments => {
                if role == Role::Owner {
                    segments = segments::list(tx, active_publication.id).await?;
                }
            }
            NewsletterTab::Forms | NewsletterTab::Pages | NewsletterTab::Appearance => {}
            NewsletterTab::Workflows => {
                sequence_items = sequences::list(tx, active_publication.id).await?;
                if role == Role::Owner {
                    sequence_runs = sequences::runs(tx, active_publication.id).await?;
                }
            }
            NewsletterTab::Sequences => {
                templates = templates::list_names(tx, active_publication.id).await?;
                sequence_items = sequences::list(tx, active_publication.id).await?;
                active_sequence = if let Some(id) = sequence_id {
                    Some(
                        sequence_items
                            .iter()
                            .find(|sequence| sequence.id == id)
                            .cloned()
                            .ok_or_else(|| laravel::abort(404))?,
                    )
                } else {
                    None
                };
                if let Some(sequence) = active_sequence.as_ref() {
                    sequence_steps = sequences::steps(tx, active_publication.id, sequence.id).await?;
                }
            }
            NewsletterTab::Recommendations => {
                recommendations = recommendations::list(tx, active_publication.id).await?;
            }
            NewsletterTab::Referrals => {
                if role == Role::Owner {
                    let subscriber_rows = tx
                        .query(
                            "SELECT s.id,s.email,s.consent_source,s.consented_at,s.status,s.referral_code,
                             (SELECT COUNT(*) FROM newsletter_subscribers r WHERE r.referred_by=s.id AND r.publication_id=s.publication_id AND r.status='subscribed') AS referral_count
                             FROM newsletter_subscribers s WHERE s.publication_id=$1
                             ORDER BY s.id DESC LIMIT $2 OFFSET $3",
                        )
                        .bind(active_publication.id)
                        .bind(PAGE_SIZE + 1)
                        .bind(((subscribers_page - 1) as i64) * PAGE_SIZE)
                        .select_as::<Subscriber>()
                        .await?;
                    let subscriber_has_more = subscriber_rows.len() > PAGE_SIZE as usize;
                    subscribers = Some(page(
                        subscriber_rows,
                        subscribers_page,
                        (subscribers_page > 1).then(|| {
                            page_url(
                                workspace,
                                active_publication.id,
                                None,
                                subscribers_page - 1,
                                campaigns_page,
                                "referrals",
                            )
                        }),
                        subscriber_has_more.then(|| {
                            page_url(
                                workspace,
                                active_publication.id,
                                None,
                                subscribers_page + 1,
                                campaigns_page,
                                "referrals",
                            )
                        }),
                    ));
                }
            }
            NewsletterTab::Sending => {
                resend_account = providers::resend_status(tx, workspace).await?;
                domains = domains::list(tx, workspace).await?;
                sender = senders::get(tx, active_publication.id).await?;
            }
            NewsletterTab::Domains => {
                resend_account = providers::resend_status(tx, workspace).await?;
                domains = domains::list(tx, workspace).await?;
            }
            NewsletterTab::Analytics | NewsletterTab::Deliverability => {
                (analytics, deliverability) = analytics::summarize(tx, active_publication.id).await?;
            }
        }
        Ok((
            publications,
            active_publication,
            active_segment,
            subscribers,
            campaigns,
            templates,
            segments,
            sequence_items,
            active_sequence,
            sequence_steps,
            sequence_runs,
            recommendations,
            resend_account,
            analytics,
            deliverability,
            domains,
            sender,
            subscriber_imports,
        ))
    })
    .await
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
pub(crate) async fn subscribe(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    publication_id: Option<uuid::Uuid>,
    input: NewSubscriber,
) -> laravel::Result<()> {
    let email = input.email.trim().to_ascii_lowercase();
    let source = input.consent_source.trim();
    let confirmed = input.confirmed;
    if !input.confirmed
        || source.is_empty()
        || source.chars().count() > 500
        || (Email { email: email.clone() }).validate().await.is_err()
    {
        return Err(laravel::abort(422));
    }
    db::transaction(async move |tx| {
        authorize(tx, workspace, user).await?;
        let publication = publications::resolve(tx, workspace, publication_id).await?;
        lock_address(tx, &email).await?;
        if tx.query("SELECT 1 FROM newsletter_global_suppressions WHERE email=$1")
            .bind(&email)
            .select_one()
            .await?
            .is_some()
        {
            return Err(laravel::abort(409));
        }
        let row=tx.query("INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at) VALUES($1,$2,$3,$4,$5) ON CONFLICT(publication_id,email) DO NOTHING RETURNING id")
            .bind(workspace).bind(publication.id).bind(email).bind(source).bind(laravel::now().timestamp().as_second()).select_one().await?;
        let Some(row) = row else { return Err(laravel::abort(409)) };
        if confirmed {
            let subscriber: uuid::Uuid = row.try_get("id")?;
            sequences::start_for_subscriber(tx, workspace, publication.id, subscriber).await?;
        }
        crate::outbox::enqueue(tx,&Changed{workspace_id:workspace,action:"subscriber_added"}).await?;
        Ok(())
    }).await
}
pub(crate) async fn suppress(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    publication_id: Option<uuid::Uuid>,
    id: uuid::Uuid,
) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        authorize_owner(tx,workspace,user).await?;
        let publication = publications::resolve(tx, workspace, publication_id).await?;
        tx.query("UPDATE newsletter_subscribers SET status='unsubscribed',unsubscribed_at=COALESCE(unsubscribed_at,$1) WHERE id=$2 AND workspace_id=$3 AND publication_id=$4 RETURNING id")
            .bind(laravel::now().timestamp().as_second()).bind(id).bind(workspace).bind(publication.id).select_one().await?.ok_or_else(||laravel::abort(404))?;
        crate::outbox::enqueue(tx,&Changed{workspace_id:workspace,action:"subscriber_unsubscribed"}).await?;
        Ok(())
    }).await
}
#[laravel::input]
#[validate(authenticated)]
pub(crate) struct Draft {
    subject: String,
    body: Option<String>,
    /// `text` (the default, for every editor that predates block documents) or `blocks`.
    format: Option<String>,
    document: Option<serde_json::Value>,
    revision: Option<i64>,
}

/// A body ready to store: plain text as typed, or a block document with its rendered text.
enum Body {
    Text(String),
    Blocks(content::Rendered),
}
pub(crate) async fn save(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    publication_id: Option<uuid::Uuid>,
    id: Option<uuid::Uuid>,
    input: Draft,
) -> laravel::Result<()> {
    let subject = input.subject.trim().to_owned();
    if subject.is_empty() || subject.chars().count() > 200 || subject.chars().any(char::is_control) {
        return Err(laravel::abort(422));
    }
    let body = match (input.format.as_deref().unwrap_or("text"), input.document) {
        ("text", None) => {
            let body = input.body.as_deref().unwrap_or_default().trim();
            if body.is_empty() || body.len() > content::MAX_BYTES {
                return Err(laravel::abort(422));
            }
            Body::Text(body.to_owned())
        }
        ("blocks", Some(document)) => Body::Blocks(content::accept(document, &subject).map_err(|refusal| {
            match refusal {
                content::Refusal::TooLarge => laravel::validation::InvalidInput::new()
                    .with(
                        "document",
                        "The issue is over 100,000 bytes as plain text or email HTML. Shorten it and save again.",
                    )
                    .into(),
                content::Refusal::Invalid => laravel::abort(422),
            }
        })?),
        _ => return Err(laravel::abort(422)),
    };
    let (format, text, document) = match body {
        Body::Text(text) => ("text", text, None),
        Body::Blocks(rendered) => ("blocks", rendered.text, Some(rendered.document)),
    };
    db::transaction(async move |tx| {
        authorize(tx,workspace,user).await?;
        let publication = publications::resolve(tx, workspace, publication_id).await?;
        let now=laravel::now().timestamp().as_second();
        if let Some(id)=id {
            let row=tx.query("SELECT revision,state,body_format FROM newsletter_campaigns WHERE id=$1 AND workspace_id=$2 AND publication_id=$3 FOR UPDATE").bind(id).bind(workspace).bind(publication.id).select_one().await?.ok_or_else(||laravel::abort(404))?;
            if input.revision!=Some(row.try_get("revision")?) || row.try_get::<String>("state")?!="draft" {return Err(laravel::abort(409))}
            // Saving a block issue as text would drop its structure, so it is never done.
            if row.try_get::<String>("body_format")?=="blocks" && format=="text" {return Err(laravel::abort(422))}
            tx.query("UPDATE newsletter_campaigns SET subject=$1,body=$2,body_format=$3,body_document=CAST($4 AS jsonb),revision=revision+1,updated_at=$5 WHERE id=$6 AND publication_id=$7").bind(&subject).bind(&text).bind(format).bind(&document).bind(now).bind(id).bind(publication.id).statement().await?;
        }else{
            tx.query("INSERT INTO newsletter_campaigns(workspace_id,publication_id,subject,body,body_format,body_document,created_at,updated_at) VALUES($1,$2,$3,$4,$5,CAST($6 AS jsonb),$7,$7)").bind(workspace).bind(publication.id).bind(&subject).bind(&text).bind(format).bind(&document).bind(now).statement().await?;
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
    /// The sealed review the owner was shown; see `review::verify`.
    review: Option<String>,
    /// The owner's explicit acknowledgement of that review.
    acknowledged: Option<bool>,
}
pub(crate) async fn queue_campaign(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    publication_id: Option<uuid::Uuid>,
    id: uuid::Uuid,
    input: SendCampaign,
) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        authorize_owner(tx, workspace, user).await?;
        if !infrastructure::delivery_enabled() {
            return Err(laravel::abort(503));
        }
        let publication = publications::resolve(tx, workspace, publication_id).await?;
        let revision = tx
            .query("SELECT revision FROM newsletter_campaigns WHERE id=$1 AND workspace_id=$2 AND publication_id=$3 AND state='draft' FOR UPDATE")
            .bind(id)
            .bind(workspace)
            .bind(publication.id)
            .scalar::<i64>()
            .await?;
        if revision != Some(input.revision) {
            return Err(laravel::abort(409));
        }
        // The confirmation must carry the review this owner acknowledged, and it must still
        // describe the send. Sender changes can't slip in between: changing the sender takes the
        // same workspace lock that `authorize_owner` holds here.
        if input.acknowledged != Some(true) {
            return Err(review::Stale::Missing.into());
        }
        let sender = senders::get(tx, publication.id).await?;
        let subject = review::Subject {
            reviewer: user,
            owner: true,
            workspace,
            publication: publication.id,
            campaign: id,
            revision: input.revision,
        };
        let reviewed = review::verify(input.review.as_deref(), &subject, sender.as_ref())?;
        // The review's blockers, checked again.
        if review::sender_blocked(sender.as_ref()) {
            return Err(review::blocked());
        }
        // The count recorded is the number actually inserted. Fewer than reviewed is safe (people
        // left or were suppressed); more means the owner never saw this audience, so nothing is
        // queued and the review must be opened again.
        let recipients = review::insert_deliveries(tx, workspace, publication.id, id).await?;
        if recipients == 0 {
            return Err(review::blocked());
        }
        if i64::try_from(recipients).map_or(true, |count| count > reviewed) {
            return Err(review::Stale::Outdated.into());
        }
        tx.query("UPDATE newsletter_campaigns SET state='queued',revision=revision+1,confirmed_at=$1,confirmed_by=$2,confirmed_revision=$3,audience_rule=$4,recipient_count=$5,sender_from_name=$6,sender_from_email=$7,sender_domain_id=$8 WHERE id=$9")
            .bind(laravel::now().timestamp().as_second())
            .bind(user)
            .bind(input.revision)
            .bind(review::AUDIENCE_RULE)
            .bind(i32::try_from(recipients).map_err(|_| laravel::abort(422))?)
            .bind(sender.as_ref().map(|sender| sender.from_name.clone()))
            .bind(sender.as_ref().map(|sender| sender.from_email.clone()))
            .bind(sender.as_ref().map(|sender| sender.domain_id))
            .bind(id)
            .statement()
            .await?;
        crate::outbox::enqueue(tx, &Changed { workspace_id: workspace, action: "newsletter_campaign_queued" }).await?;
        Ok(())
    })
    .await
}

pub mod delivery;

pub(crate) mod publications;

pub(crate) mod analytics;

pub(crate) mod domains;

pub(crate) mod senders;

pub(crate) mod recommendations;

pub(crate) mod providers;

pub(crate) mod sequences;

pub(crate) mod segments;

pub(crate) mod templates;

pub(crate) mod content;

pub(crate) mod review;

pub(crate) mod imports;

pub(crate) mod webhook;

pub mod infrastructure;

pub mod operations;

pub mod ports;

pub mod reconciliation;
