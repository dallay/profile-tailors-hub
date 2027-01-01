//! The studio's newsletter: one publication with readers in every consent state, two segments, two
//! sent issues with their delivery history, and two drafts. Rows are written with the same SQL the
//! newsletter module uses, without its outbox events, and every delivery is already finished, so
//! the dispatcher and the reconciler have nothing to pick up and no email is ever sent.

use laravel::db::{self, Transaction, seeder};

use crate::newsletters::review::AUDIENCE_RULE;

const DAY: i64 = 86_400;

const NAME: &str = "Studio Notes";
const DESCRIPTION: &str = "A fortnightly letter from Seed studio on shipping small products: what we built, what broke, and the tools we kept.";

const PUBLIC_FORM: &str = "public form";
const CONFIRMED_FORM: &str = "confirmed public form";
const CONFERENCE: &str = "Conference booth, Lisbon 2026";
const IMPORT: &str = "Imported from the previous newsletter list";

const FIRST_ISSUE_DAYS_AGO: i64 = 45;

/// Readers as (address, consent source, days since they consented).
const SUBSCRIBED: [(&str, &str, i64); 22] = [
    ("ana.ruiz", CONFIRMED_FORM, 118),
    ("ben.carter", IMPORT, 117),
    ("chloe.martin", IMPORT, 117),
    ("diego.santos", CONFERENCE, 96),
    ("elena.petrova", CONFERENCE, 96),
    ("farah.haddad", CONFERENCE, 95),
    ("george.okafor", CONFIRMED_FORM, 88),
    ("hana.sato", CONFIRMED_FORM, 81),
    ("ivan.novak", IMPORT, 117),
    ("julia.weber", CONFIRMED_FORM, 74),
    ("kofi.mensah", CONFERENCE, 95),
    ("lucia.moreno", CONFIRMED_FORM, 66),
    ("mateo.rossi", CONFIRMED_FORM, 59),
    ("nina.larsen", IMPORT, 117),
    ("omar.farouk", CONFIRMED_FORM, 52),
    ("priya.nair", CONFIRMED_FORM, 47),
    ("quinn.baker", CONFERENCE, 94),
    ("rosa.jimenez", CONFIRMED_FORM, 33),
    ("sam.oconnor", CONFIRMED_FORM, 21),
    ("tomas.silva", CONFIRMED_FORM, 14),
    ("uma.kapoor", CONFIRMED_FORM, 8),
    ("victor.dubois", CONFIRMED_FORM, 3),
];
/// Signed up on the public form and never confirmed. They have no confirmation digest or message,
/// so nothing will ever email them.
const PENDING: [(&str, i64); 5] = [
    ("wren.hughes", 6),
    ("xavier.lopez", 4),
    ("yara.cohen", 2),
    ("zoe.fischer", 1),
    ("adam.kowalski", 0),
];
/// Readers who left after the first issue, as (address, source, days consented, days since leaving).
/// `old.inbox` hard-bounced on the first issue, so the provider webhook unsubscribed it.
const UNSUBSCRIBED: [(&str, &str, i64, i64); 5] = [
    ("bruno.costa", IMPORT, 117, 44),
    ("carla.gomez", CONFERENCE, 96, 40),
    ("dmitri.ivanov", IMPORT, 117, 31),
    ("eva.lindqvist", CONFIRMED_FORM, 71, 18),
    (BOUNCED, IMPORT, 117, FIRST_ISSUE_DAYS_AGO),
];
const BOUNCED: &str = "old.inbox";
/// Readers brought in by `ana.ruiz`'s referral link.
const REFERRED: [&str; 3] = ["rosa.jimenez", "sam.oconnor", "uma.kapoor"];

struct Reader {
    id: uuid::Uuid,
    local: &'static str,
    status: &'static str,
}

struct Issue {
    subject: &'static str,
    body: &'static str,
    days_ago: i64,
}

const FIRST_ISSUE: Issue = Issue {
    subject: "Issue #1: Why we started Studio Notes",
    body: "Hi there,\n\nWelcome to the first issue of Studio Notes. Every other week we will share what we shipped, what we got wrong, and one tool worth your time.\n\nThis time: how we cut our release checklist from 40 steps to 9, and why we stopped estimating in days.\n\nThanks for reading,\nOlivia",
    days_ago: FIRST_ISSUE_DAYS_AGO,
};
const SECOND_ISSUE: Issue = Issue {
    subject: "Issue #2: The week our scheduler double-posted",
    body: "Hi again,\n\nLast Tuesday a retry loop published the same post twice. Here is the timeline, the one-line fix, and the test that now guards it.\n\nAlso inside: three reader questions about pricing pages and a short reading list on idempotency.\n\nSee you in two weeks,\nOlivia",
    days_ago: 12,
};
const DRAFTS: [(&str, &str, i64); 2] = [
    (
        "Issue #3: What 30 customer calls taught us",
        "Hi,\n\nWe spent March on the phone with customers. The short version: nobody asked for more features.\n\n[Outline]\n- The three questions we asked every time\n- What surprised us\n- What we are changing in April",
        2,
    ),
    (
        "Launch announcement: Studio Notes archive",
        "Every past issue now has a public page. Share the archive with a friend who might like it.",
        0,
    ),
];

#[seeder]
pub async fn newsletters() -> laravel::Result<()> {
    super::team().await?;
    let team = super::team::find().await?;
    let now = laravel::now().timestamp().as_second();
    db::transaction(async move |tx| {
        let publication = publication(tx, team.studio, now).await?;
        let readers = readers(tx, team.studio, publication, now).await?;
        segments(tx, team.studio, publication, now).await?;
        recommendations(tx, team.studio, publication, now).await?;

        let first_audience: Vec<&Reader> = readers.iter().filter(|reader| reader.status != "pending").collect();
        let first = sent_issue(tx, team.studio, publication, team.owner, &FIRST_ISSUE, &first_audience, now).await?;
        bounce(tx, team.studio, first, reader(&readers, BOUNCED).id, now - FIRST_ISSUE.days_ago * DAY).await?;

        let second_audience: Vec<&Reader> = readers.iter().filter(|reader| reader.status == "subscribed").collect();
        let second = sent_issue(tx, team.studio, publication, team.owner, &SECOND_ISSUE, &second_audience, now).await?;
        // A soft bounce the provider gave up on: failed, but the address stays subscribed.
        tx.query("UPDATE newsletter_deliveries SET state='failed',provider_outcome='bounced_temporary' WHERE campaign_id=$1 AND subscriber_id=$2")
            .bind(second)
            .bind(reader(&readers, "quinn.baker").id)
            .statement()
            .await?;

        for (subject, body, days_ago) in DRAFTS {
            let at = now - days_ago * DAY - 3_600;
            tx.query("INSERT INTO newsletter_campaigns(workspace_id,publication_id,subject,body,body_format,created_at,updated_at) VALUES($1,$2,$3,$4,'text',$5,$5)")
                .bind(team.studio)
                .bind(publication)
                .bind(subject)
                .bind(body)
                .bind(at)
                .statement()
                .await?;
        }
        Ok(())
    })
    .await
}

async fn publication(tx: &mut Transaction<'_>, workspace: uuid::Uuid, now: i64) -> laravel::Result<uuid::Uuid> {
    tx.query(
        "INSERT INTO newsletter_publications(workspace_id,name,description,accent_color,public_enabled,language,created_at,updated_at)
         VALUES($1,$2,$3,'#0ea5e9',true,'en',$4,$4) RETURNING id",
    )
    .bind(workspace)
    .bind(NAME)
    .bind(DESCRIPTION)
    .bind(now - 120 * DAY)
    .scalar::<uuid::Uuid>()
    .await?
    .ok_or_else(|| laravel::Error::msg("The publication insert returned no id."))
}

async fn readers(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    publication: uuid::Uuid,
    now: i64,
) -> laravel::Result<Vec<Reader>> {
    let rows = SUBSCRIBED
        .iter()
        .map(|&(local, source, days)| (local, source, days, "subscribed", None))
        .chain(
            PENDING
                .iter()
                .map(|&(local, days)| (local, PUBLIC_FORM, days, "pending", None)),
        )
        .chain(
            UNSUBSCRIBED
                .iter()
                .map(|&(local, source, days, left)| (local, source, days, "unsubscribed", Some(now - left * DAY))),
        );
    let mut readers = Vec::new();
    for (local, source, days, status, unsubscribed_at) in rows {
        let id = tx
            .query(
                "INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at,status,unsubscribed_at)
                 VALUES($1,$2,$3,$4,$5,$6,$7) RETURNING id",
            )
            .bind(workspace)
            .bind(publication)
            .bind(format!("{local}@example.test"))
            .bind(source)
            .bind(now - days * DAY)
            .bind(status)
            .bind(unsubscribed_at)
            .scalar::<uuid::Uuid>()
            .await?
            .ok_or_else(|| laravel::Error::msg("The subscriber insert returned no id."))?;
        readers.push(Reader { id, local, status });
    }
    let referrer = reader(&readers, "ana.ruiz").id;
    for local in REFERRED {
        tx.query("UPDATE newsletter_subscribers SET referred_by=$1 WHERE id=$2 AND publication_id=$3")
            .bind(referrer)
            .bind(reader(&readers, local).id)
            .bind(publication)
            .statement()
            .await?;
    }
    Ok(readers)
}

fn reader<'a>(readers: &'a [Reader], local: &str) -> &'a Reader {
    readers
        .iter()
        .find(|reader| reader.local == local)
        .expect("a seeded reader")
}

async fn segments(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    publication: uuid::Uuid,
    now: i64,
) -> laravel::Result<()> {
    for (name, status, source) in [
        ("Active readers", Some("subscribed"), None),
        ("Lisbon conference leads", None, Some(CONFERENCE)),
    ] {
        tx.query(
            "INSERT INTO newsletter_segments(workspace_id,publication_id,name,status,consent_source,created_at,updated_at)
             VALUES($1,$2,$3,$4,$5,$6,$6)",
        )
        .bind(workspace)
        .bind(publication)
        .bind(name)
        .bind(status)
        .bind(source)
        .bind(now - 60 * DAY)
        .statement()
        .await?;
    }
    Ok(())
}

async fn recommendations(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    publication: uuid::Uuid,
    now: i64,
) -> laravel::Result<()> {
    for (position, name, url, description) in [
        (
            0_i16,
            "Small Product Weekly",
            "https://example.com/small-product-weekly",
            "Short essays on building and pricing indie software.",
        ),
        (
            1,
            "The Release Notes",
            "https://example.org/release-notes",
            "A monthly digest of what shipped across open-source tooling.",
        ),
    ] {
        tx.query(
            "INSERT INTO newsletter_recommendations(workspace_id,publication_id,name,url,description,position,created_at,updated_at)
             VALUES($1,$2,$3,$4,$5,$6,$7,$7)",
        )
        .bind(workspace)
        .bind(publication)
        .bind(name)
        .bind(url)
        .bind(description)
        .bind(position)
        .bind(now - 30 * DAY)
        .statement()
        .await?;
    }
    Ok(())
}

/// An issue as `queue_campaign` leaves it once the dispatcher has delivered every recipient: queued,
/// confirmed by the owner on revision 1, and with no sender recorded, as the studio has no domain.
async fn sent_issue(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    publication: uuid::Uuid,
    owner: uuid::Uuid,
    issue: &Issue,
    audience: &[&Reader],
    now: i64,
) -> laravel::Result<uuid::Uuid> {
    let sent_at = now - issue.days_ago * DAY;
    let recipients = i32::try_from(audience.len()).map_err(|_| laravel::Error::msg("Too many recipients."))?;
    let campaign = tx
        .query(
            "INSERT INTO newsletter_campaigns(workspace_id,publication_id,subject,body,body_format,state,revision,created_at,updated_at,
                confirmed_at,confirmed_by,confirmed_revision,audience_rule,recipient_count)
             VALUES($1,$2,$3,$4,'text','queued',2,$5,$6,$6,$7,1,$8,$9) RETURNING id",
        )
        .bind(workspace)
        .bind(publication)
        .bind(issue.subject)
        .bind(issue.body)
        .bind(sent_at - 2 * DAY)
        .bind(sent_at)
        .bind(owner)
        .bind(AUDIENCE_RULE)
        .bind(recipients)
        .scalar::<uuid::Uuid>()
        .await?
        .ok_or_else(|| laravel::Error::msg("The issue insert returned no id."))?;
    for (offset, reader) in (0..).zip(audience) {
        tx.query(
            "INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,publication_id,state,provider_outcome,attempts,claimed_at)
             VALUES($1,$2,$3,'sent','delivered',1,$4)",
        )
        .bind(campaign)
        .bind(reader.id)
        .bind(publication)
        .bind(sent_at + offset)
        .statement()
        .await?;
    }
    Ok(campaign)
}

/// What the webhook records for a permanent bounce besides unsubscribing the reader: the delivery
/// is suppressed, and so is the address, for this workspace and globally.
async fn bounce(
    tx: &mut Transaction<'_>,
    workspace: uuid::Uuid,
    campaign: uuid::Uuid,
    subscriber: uuid::Uuid,
    at: i64,
) -> laravel::Result<()> {
    tx.query("UPDATE newsletter_deliveries SET state='suppressed',provider_outcome='bounced' WHERE campaign_id=$1 AND subscriber_id=$2")
        .bind(campaign)
        .bind(subscriber)
        .statement()
        .await?;
    tx.query("INSERT INTO newsletter_provider_suppressions(workspace_id,subscriber_id,reason,created_at) VALUES($1,$2,'bounced',$3)")
        .bind(workspace)
        .bind(subscriber)
        .bind(at)
        .statement()
        .await?;
    tx.query("INSERT INTO newsletter_global_suppressions(email,reason,created_at) VALUES($1,'bounced',$2) ON CONFLICT(email) DO NOTHING")
        .bind(format!("{BOUNCED}@example.test"))
        .bind(at)
        .statement()
        .await?;
    Ok(())
}
