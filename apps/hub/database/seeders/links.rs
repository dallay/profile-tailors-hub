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

const LINKS: [SeedLink; 13] = [
    SeedLink {
        slug: "rust-book",
        destination: "https://doc.rust-lang.org/book/",
        collection: Some("Docs and guides"),
        days_ago: 29,
        clicks: 184,
    },
    SeedLink {
        slug: "vue-guide",
        destination: "https://vuejs.org/guide/introduction.html",
        collection: Some("Docs and guides"),
        days_ago: 27,
        clicks: 97,
    },
    SeedLink {
        slug: "winter-sale",
        destination: "https://example.com/sale?utm_source=newsletter&utm_medium=email&utm_campaign=winter-sale",
        collection: Some("Newsletter"),
        days_ago: 25,
        clicks: 61,
    },
    SeedLink {
        slug: "mdn-http",
        destination: "https://developer.mozilla.org/en-US/docs/Web/HTTP",
        collection: Some("Docs and guides"),
        days_ago: 22,
        clicks: 43,
    },
    SeedLink {
        slug: "issue-12",
        destination: "https://example.com/newsletter/issue-12?utm_source=linkedin&utm_medium=social&utm_campaign=issue-12",
        collection: Some("Newsletter"),
        days_ago: 20,
        clicks: 128,
    },
    SeedLink {
        slug: "old-webinar",
        destination: "https://example.org/events/webinar-recording",
        collection: None,
        days_ago: 18,
        clicks: 12,
    },
    SeedLink {
        slug: "launch-waitlist",
        destination: "https://example.com/launch/waitlist?utm_source=threads&utm_medium=social&utm_campaign=spring-launch",
        collection: Some("Spring launch"),
        days_ago: 14,
        clicks: 236,
    },
    SeedLink {
        slug: "launch-pricing",
        destination: "https://example.com/pricing?utm_source=linkedin&utm_medium=social&utm_campaign=spring-launch",
        collection: Some("Spring launch"),
        days_ago: 12,
        clicks: 154,
    },
    SeedLink {
        slug: "issue-13",
        destination: "https://example.com/newsletter/issue-13?utm_source=newsletter&utm_medium=email&utm_campaign=issue-13",
        collection: Some("Newsletter"),
        days_ago: 9,
        clicks: 88,
    },
    SeedLink {
        slug: "launch-demo",
        destination: "https://example.com/launch/demo",
        collection: Some("Spring launch"),
        days_ago: 6,
        clicks: 71,
    },
    SeedLink {
        slug: "postgres-docs",
        destination: "https://www.postgresql.org/docs/current/",
        collection: Some("Docs and guides"),
        days_ago: 4,
        clicks: 19,
    },
    SeedLink {
        slug: "team-handbook",
        destination: "https://example.org/handbook/publishing",
        collection: None,
        days_ago: 2,
        clicks: 5,
    },
    SeedLink {
        slug: "launch-press-kit",
        destination: "https://example.com/press/spring-launch",
        collection: Some("Spring launch"),
        days_ago: 0,
        clicks: 0,
    },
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
