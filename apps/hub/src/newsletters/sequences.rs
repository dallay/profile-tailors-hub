use laravel::{
    db::{self, FromRow, Transaction},
    validation::invalid,
};
use serde::{Deserialize, Serialize};

use crate::workflows::newsletter_sequence::RunNewsletterSequence;

#[derive(Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Sequence {
    pub id: uuid::Uuid,
    pub name: String,
    pub trigger: String,
    pub status: String,
    pub step_count: i64,
    pub run_count: i64,
}

#[derive(Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Step {
    pub id: uuid::Uuid,
    pub sequence_id: uuid::Uuid,
    pub position: i16,
    pub kind: String,
    pub template_id: Option<uuid::Uuid>,
    pub template_name: Option<String>,
    pub delay_days: i16,
}

#[derive(Clone, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Run {
    pub id: uuid::Uuid,
    pub sequence_id: uuid::Uuid,
    pub sequence_name: String,
    pub subscriber_email: String,
    pub status: String,
    pub current_step: i16,
    pub started_at: i64,
    pub finished_at: Option<i64>,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct NewSequence {
    #[validate(required, max_length(120))]
    name: String,
    #[serde(default)]
    #[validate(max_items(20))]
    steps: Vec<NewStep>,
}

#[laravel::input]
#[validate(anyone)]
struct NewStep {
    kind: String,
    template_id: Option<uuid::Uuid>,
    delay_days: Option<i16>,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct StatusInput {
    status: String,
}

#[derive(Clone, FromRow, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StepSnapshot {
    pub(crate) id: uuid::Uuid,
    pub(crate) position: i16,
    pub(crate) kind: String,
    pub(crate) delay_days: i16,
    pub(crate) subject: Option<String>,
    pub(crate) body: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Snapshot {
    pub(crate) active: bool,
    pub(crate) current_step: i16,
    pub(crate) steps: Vec<StepSnapshot>,
}

pub(crate) async fn list(tx: &mut Transaction<'_>, publication: uuid::Uuid) -> laravel::Result<Vec<Sequence>> {
    tx.query(
        "WITH page_sequences AS (
             SELECT id, name, trigger, status, created_at
             FROM newsletter_sequences
             WHERE publication_id=$1
             ORDER BY created_at DESC, id DESC
             LIMIT 100
         ),
         step_counts AS (
             SELECT sequence_id, COUNT(*) AS step_count
             FROM newsletter_sequence_steps
             WHERE publication_id=$1
             GROUP BY sequence_id
         ),
         run_counts AS (
             SELECT sequence_id, COUNT(*) AS run_count
             FROM newsletter_sequence_runs
             WHERE publication_id=$1
             GROUP BY sequence_id
         )
         SELECT s.id, s.name, s.trigger, s.status,
                COALESCE(st.step_count, 0) AS step_count,
                COALESCE(rn.run_count, 0) AS run_count
         FROM page_sequences s
         LEFT JOIN step_counts st ON st.sequence_id=s.id
         LEFT JOIN run_counts rn ON rn.sequence_id=s.id
         ORDER BY s.created_at DESC, s.id DESC",
    )
    .bind(publication)
    .select_as::<Sequence>()
    .await
}

pub(crate) async fn steps(
    tx: &mut Transaction<'_>,
    publication: uuid::Uuid,
    sequence: uuid::Uuid,
) -> laravel::Result<Vec<Step>> {
    tx.query(
        "SELECT s.id,s.sequence_id,s.position,s.kind,s.template_id,t.name AS template_name,s.delay_days
         FROM newsletter_sequence_steps s LEFT JOIN newsletter_templates t ON t.id=s.template_id
         WHERE s.publication_id=$1 AND s.sequence_id=$2 ORDER BY s.position",
    )
    .bind(publication)
    .bind(sequence)
    .select_as::<Step>()
    .await
}

pub(crate) async fn runs(tx: &mut Transaction<'_>, publication: uuid::Uuid) -> laravel::Result<Vec<Run>> {
    tx.query(
        "SELECT r.id,r.sequence_id,w.name AS sequence_name,s.email AS subscriber_email,r.status,r.current_step,r.started_at,r.finished_at
         FROM newsletter_sequence_runs r
         JOIN newsletter_sequences w ON w.id=r.sequence_id AND w.publication_id=r.publication_id
         JOIN newsletter_subscribers s ON s.id=r.subscriber_id AND s.publication_id=r.publication_id
         WHERE r.publication_id=$1 ORDER BY r.started_at DESC,r.id DESC LIMIT 50",
    )
    .bind(publication)
    .select_as::<Run>()
    .await
}

pub(crate) async fn create(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    publication_id: Option<uuid::Uuid>,
    input: NewSequence,
) -> laravel::Result<uuid::Uuid> {
    let name = input.name.trim().to_owned();
    if name.is_empty() || name.chars().any(char::is_control) {
        return Err(laravel::abort(422));
    }
    if input.steps.is_empty() || input.steps.len() > 20 {
        invalid!(steps => "Add between one and twenty sequence steps.");
    }
    let mut has_email = false;
    let mut steps = Vec::with_capacity(input.steps.len());
    for (index, input_step) in input.steps.into_iter().enumerate() {
        let position = i16::try_from(index + 1).map_err(|_| laravel::abort(422))?;
        let (kind, template_id, delay_days) = match input_step.kind.as_str() {
            "email" => {
                let Some(template) = input_step.template_id else {
                    invalid!(steps => "Choose a Template for each Email step.");
                };
                if input_step.delay_days.unwrap_or_default() != 0 {
                    invalid!(steps => "Add a Wait step to delay an Email.");
                }
                has_email = true;
                ("email", Some(template), 0)
            }
            "wait" => {
                let delay = input_step.delay_days.unwrap_or_default();
                if input_step.template_id.is_some() || !(1..=365).contains(&delay) {
                    invalid!(steps => "Wait steps need a delay from one to 365 days.");
                }
                ("wait", None, delay)
            }
            _ => invalid!(steps => "Sequence steps must be Email or Wait."),
        };
        steps.push((position, kind, template_id, delay_days));
    }
    if !has_email {
        invalid!(steps => "Add at least one Email step to the Sequence.");
    }

    db::transaction(async move |tx| {
        super::authorize_owner(tx, workspace, user).await?;
        let publication = super::publications::resolve(tx, workspace, publication_id).await?;
        for (_, kind, template_id, _) in &steps {
            if *kind == "email" {
                tx.query("SELECT id FROM newsletter_templates WHERE id=$1 AND publication_id=$2")
                    .bind(template_id)
                    .bind(publication.id)
                    .select_one()
                    .await?
                    .ok_or_else(|| laravel::abort(404))?;
            }
        }
        let now = laravel::now().timestamp().as_second();
        let row = tx
            .query(
                "INSERT INTO newsletter_sequences(workspace_id,publication_id,name,trigger,status,created_at,updated_at)
                 VALUES($1,$2,$3,'subscriber_confirmed','draft',$4,$4) ON CONFLICT DO NOTHING RETURNING id",
            )
            .bind(workspace)
            .bind(publication.id)
            .bind(name)
            .bind(now)
            .select_one()
            .await?;
        let Some(row) = row else { return Err(laravel::abort(409)) };
        let id: uuid::Uuid = row.try_get("id")?;
        for (position, kind, template_id, delay_days) in steps {
            tx.query(
                "INSERT INTO newsletter_sequence_steps(sequence_id,publication_id,position,kind,template_id,delay_days,created_at)
                 VALUES($1,$2,$3,$4,$5,$6,$7)",
            )
            .bind(id)
            .bind(publication.id)
            .bind(position)
            .bind(kind)
            .bind(template_id)
            .bind(delay_days)
            .bind(now)
            .statement()
            .await?;
        }
        crate::outbox::enqueue(tx, &super::Changed { workspace_id: workspace, action: "newsletter_sequence_created" }).await?;
        Ok(id)
    })
    .await
}

pub(crate) async fn update_status(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    publication_id: Option<uuid::Uuid>,
    id: uuid::Uuid,
    input: StatusInput,
) -> laravel::Result<()> {
    if !matches!(input.status.as_str(), "active" | "paused") {
        return Err(laravel::abort(422));
    }
    db::transaction(async move |tx| {
        super::authorize_owner(tx, workspace, user).await?;
        let publication = super::publications::resolve(tx, workspace, publication_id).await?;
        let now = laravel::now().timestamp().as_second();
        let row = if input.status == "active" {
            tx.query(
                "UPDATE newsletter_sequences SET status='active',activated_at=COALESCE(activated_at,$1),updated_at=$1
                 WHERE id=$2 AND workspace_id=$3 AND publication_id=$4 AND status IN ('draft','paused') RETURNING id",
            )
            .bind(now)
            .bind(id)
            .bind(workspace)
            .bind(publication.id)
            .select_one()
            .await?
        } else {
            tx.query(
                "UPDATE newsletter_sequences SET status='paused',updated_at=$1
                 WHERE id=$2 AND workspace_id=$3 AND publication_id=$4 AND status='active' RETURNING id",
            )
            .bind(now)
            .bind(id)
            .bind(workspace)
            .bind(publication.id)
            .select_one()
            .await?
        };
        row.ok_or_else(|| laravel::abort(409))?;
        crate::outbox::enqueue(
            tx,
            &super::Changed {
                workspace_id: workspace,
                action: "newsletter_sequence_status_changed",
            },
        )
        .await?;
        Ok(())
    })
    .await
}

pub(crate) async fn start_for_subscriber(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    publication: uuid::Uuid,
    subscriber: uuid::Uuid,
) -> laravel::Result<()> {
    let sequences = tx
        .query("SELECT id FROM newsletter_sequences WHERE publication_id=$1 AND status='active' AND trigger='subscriber_confirmed' ORDER BY id")
        .bind(publication)
        .select_as::<uuid::Uuid>()
        .await?;
    for sequence in sequences {
        let row = tx
            .query(
                "INSERT INTO newsletter_sequence_runs(workspace_id,publication_id,sequence_id,subscriber_id,status,current_step,started_at)
                 VALUES($1,$2,$3,$4,'queued',0,$5) ON CONFLICT(sequence_id,subscriber_id) DO NOTHING RETURNING id",
            )
            .bind(workspace)
            .bind(publication)
            .bind(sequence)
            .bind(subscriber)
            .bind(laravel::now().timestamp().as_second())
            .select_one()
            .await?;
        let Some(row) = row else { continue };
        let run_id: uuid::Uuid = row.try_get("id")?;
        let started = RunNewsletterSequence { run_id }
            .start()
            .unique(format!("newsletter-sequence-run:{run_id}"))
            .await?;
        tx.query("UPDATE newsletter_sequence_runs SET workflow_run_id=$1 WHERE id=$2")
            .bind(started.id())
            .bind(run_id)
            .statement()
            .await?;
    }
    Ok(())
}

pub(crate) async fn workflow_snapshot(run_id: uuid::Uuid) -> laravel::Result<Snapshot> {
    db::transaction(async move |tx| {
        let row = tx
            .query(
                "SELECT r.current_step,s.status AS sequence_status,sub.status AS subscriber_status,w.archived_at
                 FROM newsletter_sequence_runs r
                 JOIN newsletter_sequences s ON s.id=r.sequence_id AND s.publication_id=r.publication_id
                 JOIN newsletter_subscribers sub ON sub.id=r.subscriber_id AND sub.publication_id=r.publication_id
                 JOIN workspaces w ON w.id=r.workspace_id WHERE r.id=$1",
            )
            .bind(run_id)
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        let active = row.try_get::<String>("sequence_status")? == "active"
            && row.try_get::<String>("subscriber_status")? == "subscribed"
            && row.try_get::<Option<i64>>("archived_at")?.is_none();
        let current_step: i16 = row.try_get("current_step")?;
        let steps = tx
            .query(
                "SELECT st.id,st.position,st.kind,st.delay_days,t.subject,t.body
                 FROM newsletter_sequence_runs r JOIN newsletter_sequence_steps st
                   ON st.sequence_id=r.sequence_id AND st.publication_id=r.publication_id
                 LEFT JOIN newsletter_templates t ON t.id=st.template_id AND t.publication_id=st.publication_id
                 WHERE r.id=$1 ORDER BY st.position",
            )
            .bind(run_id)
            .select_as::<StepSnapshot>()
            .await?;
        Ok(Snapshot {
            active,
            current_step,
            steps,
        })
    })
    .await
}

pub(crate) async fn still_active(run_id: uuid::Uuid) -> laravel::Result<bool> {
    db::transaction(async move |tx| {
        Ok(tx
            .query(
                "SELECT 1 FROM newsletter_sequence_runs r
                 JOIN newsletter_sequences s ON s.id=r.sequence_id AND s.publication_id=r.publication_id
                 JOIN newsletter_subscribers sub ON sub.id=r.subscriber_id AND sub.publication_id=r.publication_id
                 JOIN workspaces w ON w.id=r.workspace_id
                 WHERE r.id=$1 AND s.status='active' AND sub.status='subscribed' AND w.archived_at IS NULL",
            )
            .bind(run_id)
            .select_one()
            .await?
            .is_some())
    })
    .await
}

pub(crate) async fn queue_email(run_id: uuid::Uuid, step: StepSnapshot) -> laravel::Result<bool> {
    db::transaction(async move |tx| {
        let row = tx
            .query(
                "SELECT r.workspace_id,r.publication_id,r.sequence_id,r.subscriber_id,r.status AS run_status,
                        s.status AS sequence_status,sub.status AS subscriber_status,w.archived_at
                 FROM newsletter_sequence_runs r
                 JOIN newsletter_sequences s ON s.id=r.sequence_id AND s.publication_id=r.publication_id
                 JOIN newsletter_subscribers sub ON sub.id=r.subscriber_id AND sub.publication_id=r.publication_id
                 JOIN workspaces w ON w.id=r.workspace_id
                 WHERE r.id=$1 FOR UPDATE OF r,s,sub,w",
            )
            .bind(run_id)
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        let workspace: uuid::Uuid = row.try_get("workspace_id")?;
        let publication: uuid::Uuid = row.try_get("publication_id")?;
        let subscriber: uuid::Uuid = row.try_get("subscriber_id")?;
        let status: String = row.try_get("run_status")?;
        let sequence_status: String = row.try_get("sequence_status")?;
        let subscriber_status: String = row.try_get("subscriber_status")?;
        let archived: Option<i64> = row.try_get("archived_at")?;
        if status != "running" || sequence_status != "active" || subscriber_status != "subscribed" || archived.is_some() {
            tx.query("UPDATE newsletter_sequence_runs SET status='cancelled',finished_at=$1 WHERE id=$2 AND status NOT IN ('completed','cancelled')")
                .bind(laravel::now().timestamp().as_second())
                .bind(run_id)
                .statement()
                .await?;
            return Ok(false);
        }
        if tx.query("SELECT 1 FROM newsletter_sequence_step_runs WHERE run_id=$1 AND step_id=$2")
            .bind(run_id)
            .bind(step.id)
            .select_one()
            .await?
            .is_some()
        {
            return Ok(true);
        }
        let subject = step.subject.ok_or_else(|| laravel::abort(409))?;
        let body = step.body.ok_or_else(|| laravel::abort(409))?;
        let now = laravel::now().timestamp().as_second();
        let campaign = tx
            .query(
                "INSERT INTO newsletter_campaigns(workspace_id,publication_id,subject,body,revision,state,created_at,updated_at,is_automation)
                 VALUES($1,$2,$3,$4,1,'queued',$5,$5,true) RETURNING id",
            )
            .bind(workspace)
            .bind(publication)
            .bind(subject)
            .bind(body)
            .bind(now)
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(500))?;
        let campaign: uuid::Uuid = campaign.try_get("id")?;
        tx.query("INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,publication_id) VALUES($1,$2,$3)")
            .bind(campaign)
            .bind(subscriber)
            .bind(publication)
            .statement()
            .await?;
        tx.query("INSERT INTO newsletter_sequence_step_runs(run_id,step_id,campaign_id,sequence_id,publication_id) VALUES($1,$2,$3,$4,$5)")
            .bind(run_id)
            .bind(step.id)
            .bind(campaign)
            .bind(row.try_get::<uuid::Uuid>("sequence_id")?)
            .bind(publication)
            .statement()
            .await?;
        tx.query("UPDATE newsletter_sequence_runs SET current_step=$1 WHERE id=$2")
            .bind(step.position)
            .bind(run_id)
            .statement()
            .await?;
        crate::outbox::enqueue(tx, &super::Changed { workspace_id: workspace, action: "newsletter_sequence_email_queued" }).await?;
        Ok(true)
    })
    .await
}

pub(crate) async fn set_run_status(run_id: uuid::Uuid, status: &str, position: i16) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_sequence_runs SET status=$1,current_step=$2,finished_at=CASE WHEN $1 IN ('completed','cancelled') THEN $3 ELSE finished_at END WHERE id=$4")
            .bind(status)
            .bind(position)
            .bind(laravel::now().timestamp().as_second())
            .bind(run_id)
            .statement()
            .await?;
        Ok(())
    })
    .await?;
    Ok(())
}
