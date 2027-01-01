//! Short links for the studio, saved through the links application so slugs and destinations pass
//! the same rules as the Links page. Links are created oldest first with back-dated timestamps.

use laravel::db::{self, col, seeder, values};

use crate::links::{
    application,
    collections::{self, NewCollection},
    domain::LinkInput,
    infrastructure::PostgresLinkStore,
};

const DAY: i64 = 86_400;

struct SeedLink {
    slug: &'static str,
    destination: &'static str,
    collection: Option<&'static str>,
    days_ago: i64,
    clicks: i64,
}

const COLLECTIONS: [&str; 3] = ["Spring launch", "Docs and guides", "Newsletter"];

const fn link(
    slug: &'static str,
    destination: &'static str,
    collection: Option<&'static str>,
    days_ago: i64,
    clicks: i64,
) -> SeedLink {
    SeedLink {
        slug,
        destination,
        collection,
        days_ago,
        clicks,
    }
}

/// Slug, destination, collection, days since it was created, clicks.
const LINKS: [SeedLink; 13] = [
    link(
        "rust-book",
        "https://doc.rust-lang.org/book/",
        Some("Docs and guides"),
        29,
        184,
    ),
    link(
        "vue-guide",
        "https://vuejs.org/guide/introduction.html",
        Some("Docs and guides"),
        27,
        97,
    ),
    link(
        "winter-sale",
        "https://example.com/sale?utm_source=newsletter&utm_medium=email&utm_campaign=winter-sale",
        Some("Newsletter"),
        25,
        61,
    ),
    link(
        "mdn-http",
        "https://developer.mozilla.org/en-US/docs/Web/HTTP",
        Some("Docs and guides"),
        22,
        43,
    ),
    link(
        "issue-12",
        "https://example.com/newsletter/issue-12?utm_source=linkedin&utm_medium=social&utm_campaign=issue-12",
        Some("Newsletter"),
        20,
        128,
    ),
    link(
        "old-webinar",
        "https://example.org/events/webinar-recording",
        None,
        18,
        12,
    ),
    link(
        "launch-waitlist",
        "https://example.com/launch/waitlist?utm_source=threads&utm_medium=social&utm_campaign=spring-launch",
        Some("Spring launch"),
        14,
        236,
    ),
    link(
        "launch-pricing",
        "https://example.com/pricing?utm_source=linkedin&utm_medium=social&utm_campaign=spring-launch",
        Some("Spring launch"),
        12,
        154,
    ),
    link(
        "issue-13",
        "https://example.com/newsletter/issue-13?utm_source=newsletter&utm_medium=email&utm_campaign=issue-13",
        Some("Newsletter"),
        9,
        88,
    ),
    link(
        "launch-demo",
        "https://example.com/launch/demo",
        Some("Spring launch"),
        6,
        71,
    ),
    link(
        "postgres-docs",
        "https://www.postgresql.org/docs/current/",
        Some("Docs and guides"),
        4,
        19,
    ),
    link("team-handbook", "https://example.org/handbook/publishing", None, 2, 5),
    link(
        "launch-press-kit",
        "https://example.com/press/spring-launch",
        Some("Spring launch"),
        0,
        0,
    ),
];

const EXPIRED: &str = "old-webinar";
const ARCHIVED: &str = "winter-sale";

#[seeder]
pub async fn links() -> laravel::Result<()> {
    super::team().await?;
    let team = super::team::find().await?;
    let now = laravel::now().timestamp().as_second();

    let mut collection_ids = Vec::new();
    for name in COLLECTIONS {
        let input: NewCollection = serde_json::from_value(serde_json::json!({ "name": name }))?;
        collection_ids.push((name, collections::create(team.studio, team.owner, input).await?));
    }
    let collection_id = |name: &str| collection_ids.iter().find(|(n, _)| *n == name).map(|(_, id)| *id);

    for link in &LINKS {
        // Saving "in the past" lets the expired link pass the future-expiry rule it had when created.
        let created_at = now - link.days_ago * DAY;
        let input = LinkInput {
            slug: Some(link.slug.to_owned()),
            destination: Some(link.destination.to_owned()),
            expires_at: (link.slug == EXPIRED).then_some(now - 3 * DAY),
            collection_id: link.collection.and_then(collection_id),
            action: None,
            revision: None,
        };
        save(team.studio, team.owner, None, input, created_at).await?;
        record_clicks(link.slug, link.clicks).await?;
    }
    archive(team.studio, team.owner, ARCHIVED, now).await
}

async fn save(
    workspace: uuid::Uuid,
    user: uuid::Uuid,
    id: Option<uuid::Uuid>,
    input: LinkInput,
    now: i64,
) -> laravel::Result<()> {
    application::save(&PostgresLinkStore, workspace, user, id, input, now)
        .await?
        .map_err(|error| laravel::Error::msg(format!("Could not seed a short link: {error:?}")))
}

/// The redirect keeps only a running counter, so setting the total matches replaying every visit.
async fn record_clicks(slug: &str, clicks: i64) -> laravel::Result<()> {
    db::table("short_links")
        .filter(col("slug").eq(slug))
        .update(values! { clicks: clicks })
        .await?;
    Ok(())
}

async fn archive(workspace: uuid::Uuid, user: uuid::Uuid, slug: &str, now: i64) -> laravel::Result<()> {
    let id = db::table("short_links")
        .filter(col("slug").eq(slug))
        .value::<uuid::Uuid>("id")
        .await?
        .ok_or_else(|| laravel::Error::msg("The link to archive was not seeded."))?;
    let input = LinkInput {
        slug: None,
        destination: None,
        expires_at: None,
        collection_id: None,
        action: Some("archive".to_owned()),
        revision: Some(1),
    };
    save(workspace, user, Some(id), input, now).await
}
