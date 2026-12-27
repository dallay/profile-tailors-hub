use app::models::User;
use laravel::{
    db::{self, col},
    testing::prelude::*,
};

mod newsletter_support;

use newsletter_support::{fixture, subscribe};

/// Seeds `rows` as (email, subscriber status, delivery state, provider outcome) for one
/// publication, all on a single issue. A `None` state adds the subscriber without a delivery.
async fn seed(
    app: &Application,
    owner: &User,
    workspace: uuid::Uuid,
    publication: uuid::Uuid,
    rows: &[(&str, &str, Option<&str>, Option<&str>)],
) -> laravel::Result<()> {
    for (email, _, _, _) in rows {
        subscribe(app, owner, workspace, publication, email).await;
    }
    app.post(format!(
        "/w/{workspace}/newsletters/campaigns?publicationId={publication}"
    ))
    .acting_as(owner)
    .header("X-Inertia", "true")
    .form([("subject", "Analytics issue"), ("body", "Issue content")])
    .await
    .assert_redirect();
    let campaign = db::table("newsletter_campaigns")
        .filter(col("publication_id").eq(publication))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("analytics issue");
    let rows: Vec<(String, String, Option<String>, Option<String>)> = rows
        .iter()
        .map(|(email, status, state, outcome)| {
            (
                (*email).to_owned(),
                (*status).to_owned(),
                state.map(str::to_owned),
                outcome.map(str::to_owned),
            )
        })
        .collect();
    db::transaction(async move |tx| {
        for (email, status, state, outcome) in rows {
            let subscriber: uuid::Uuid = tx
                .query("UPDATE newsletter_subscribers SET status=$3 WHERE publication_id=$1 AND email=$2 RETURNING id")
                .bind(publication)
                .bind(email)
                .bind(status)
                .select_one()
                .await?
                .expect("seeded subscriber")
                .try_get("id")?;
            if let Some(state) = state {
                tx.query("INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,state,provider_outcome,publication_id) SELECT $1,$2,$3,$4,publication_id FROM newsletter_campaigns WHERE id=$1")
                    .bind(campaign)
                    .bind(subscriber)
                    .bind(state)
                    .bind(outcome)
                    .statement()
                    .await?;
            }
        }
        Ok(())
    })
    .await?;
    Ok(())
}

#[laravel::test]
async fn publication_analytics_count_only_that_publications_rows_for_every_reader(
    app: Application,
) -> laravel::Result<()> {
    let tenant = fixture(&app, "Analytics tenant").await?;
    let other = fixture(&app, "Analytics other tenant").await?;
    seed(
        &app,
        &tenant.owner,
        tenant.workspace,
        tenant.main,
        &[
            ("sent-a@example.test", "subscribed", Some("sent"), Some("delivered")),
            (
                "sent-b@example.test",
                "subscribed",
                Some("sent"),
                Some("bounced_temporary"),
            ),
            ("pending@example.test", "subscribed", Some("pending"), None),
            ("sending@example.test", "subscribed", Some("sending"), None),
            ("uncertain@example.test", "subscribed", Some("uncertain"), None),
            ("failed@example.test", "unsubscribed", Some("failed"), Some("bounced")),
            (
                "suppressed@example.test",
                "unsubscribed",
                Some("suppressed"),
                Some("complained"),
            ),
            ("waiting@example.test", "pending", None, None),
        ],
    )
    .await?;
    // Every state and outcome again in the sibling publication and in another workspace:
    // none of it may leak into the main publication's numbers.
    let noise: &[(&str, &str, Option<&str>, Option<&str>)] = &[
        ("n-sent@example.test", "subscribed", Some("sent"), Some("delivered")),
        ("n-pending@example.test", "subscribed", Some("pending"), None),
        ("n-sending@example.test", "subscribed", Some("sending"), None),
        ("n-uncertain@example.test", "subscribed", Some("uncertain"), None),
        ("n-failed@example.test", "subscribed", Some("failed"), Some("bounced")),
        (
            "n-suppressed@example.test",
            "unsubscribed",
            Some("suppressed"),
            Some("complained"),
        ),
        ("n-idle@example.test", "subscribed", None, None),
    ];
    seed(&app, &tenant.owner, tenant.workspace, tenant.second, noise).await?;
    seed(&app, &other.owner, other.workspace, other.main, noise).await?;

    let page = format!(
        "/w/{}/newsletters?publicationId={}&tab=analytics",
        tenant.workspace, tenant.main
    );
    for reader in [&tenant.owner, &tenant.member] {
        app.get(&page)
            .acting_as(reader)
            .await
            .assert_inertia()
            .component("Newsletters")
            .equals("analytics.subscribers", 8)
            .equals("analytics.activeSubscribers", 5)
            .equals("analytics.sent", 2)
            .equals("analytics.pending", 2)
            .equals("analytics.uncertain", 1)
            .equals("analytics.failed", 1)
            .equals("analytics.suppressed", 1)
            .equals("deliverability.bounced", 2)
            .equals("deliverability.complained", 1);
    }
    let outsider = app.get(&page).acting_as(&other.owner).await;
    assert!(
        matches!(outsider.status().as_u16(), 403 | 404),
        "an outsider must not read another workspace's analytics, got {}",
        outsider.status()
    );
    Ok(())
}

#[laravel::test]
async fn an_empty_publication_reports_zero_counts(app: Application) -> laravel::Result<()> {
    let tenant = fixture(&app, "Analytics empty").await?;
    app.get(format!(
        "/w/{}/newsletters?publicationId={}&tab=analytics",
        tenant.workspace, tenant.second
    ))
    .acting_as(&tenant.owner)
    .await
    .assert_inertia()
    .equals("analytics.subscribers", 0)
    .equals("analytics.activeSubscribers", 0)
    .equals("analytics.sent", 0)
    .equals("analytics.pending", 0)
    .equals("analytics.uncertain", 0)
    .equals("analytics.failed", 0)
    .equals("analytics.suppressed", 0)
    .equals("deliverability.bounced", 0)
    .equals("deliverability.complained", 0);
    Ok(())
}
