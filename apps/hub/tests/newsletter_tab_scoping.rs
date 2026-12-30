use app::models::User;
use laravel::{
    db::{self, col, values},
    testing::prelude::*,
};
use std::sync::{Arc, Mutex};

async fn create_workspace(app: &Application, owner: &User, name: &str) -> laravel::Result<(uuid::Uuid, uuid::Uuid)> {
    app.post("/workspaces")
        .acting_as(owner)
        .json(json!({ "name": name }))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq(name))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("workspace");
    // Ensure main publication exists.
    app.get(format!("/w/{workspace}/newsletters?tab=overview"))
        .acting_as(owner)
        .await
        .assert_ok();
    let publication = db::table("newsletter_publications")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("publication");
    Ok((workspace, publication))
}

/// Every one of the 17 newsletter tabs must execute only its mapped newsletter queries,
/// and non-campaign tabs must execute zero queries against `newsletter_campaigns` (except
/// analytics/deliverability/overview which join `newsletter_deliveries` to `newsletter_campaigns`
/// for aggregate delivery counts).
#[laravel::test]
async fn every_newsletter_tab_runs_only_its_mapped_queries(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let (workspace, publication) = create_workspace(&app, &owner, "Tab query scoping").await?;

    let captured: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let listener_buf = Arc::clone(&captured);
    db::listen(move |info| {
        listener_buf.lock().unwrap().push(info.sql.clone());
    });

    // Expected newsletter tables queried for each of the 17 tabs (in addition to `newsletter_publications`).
    let cases: &[(&str, &[&str], &[&str])] = &[
        (
            "overview",
            &[
                "newsletter_subscribers",
                "newsletter_deliveries",
                "newsletter_publication_senders",
                "newsletter_templates",
            ],
            &[
                "newsletter_segments",
                "newsletter_sequences",
                "newsletter_sequence_runs",
                "newsletter_recommendations",
                "newsletter_provider_accounts",
                "newsletter_subscriber_imports",
            ],
        ),
        (
            "issues",
            &["newsletter_campaigns"],
            &[
                "newsletter_subscribers",
                "newsletter_templates",
                "newsletter_segments",
                "newsletter_sequences",
                "newsletter_sequence_runs",
                "newsletter_recommendations",
                "newsletter_provider_accounts",
                "newsletter_domains",
                "newsletter_publication_senders",
                "newsletter_subscriber_imports",
            ],
        ),
        (
            "drafts",
            &["newsletter_campaigns"],
            &[
                "newsletter_subscribers",
                "newsletter_templates",
                "newsletter_segments",
                "newsletter_sequences",
                "newsletter_sequence_runs",
                "newsletter_recommendations",
                "newsletter_provider_accounts",
                "newsletter_domains",
                "newsletter_publication_senders",
                "newsletter_subscriber_imports",
            ],
        ),
        (
            "templates",
            &["newsletter_templates"],
            &[
                "newsletter_campaigns",
                "newsletter_subscribers",
                "newsletter_segments",
                "newsletter_sequences",
                "newsletter_sequence_runs",
                "newsletter_recommendations",
                "newsletter_provider_accounts",
                "newsletter_domains",
                "newsletter_publication_senders",
                "newsletter_subscriber_imports",
            ],
        ),
        (
            "subscribers",
            &["newsletter_subscribers", "newsletter_subscriber_imports"],
            &[
                "newsletter_campaigns",
                "newsletter_templates",
                "newsletter_segments",
                "newsletter_sequences",
                "newsletter_sequence_runs",
                "newsletter_recommendations",
                "newsletter_provider_accounts",
                "newsletter_domains",
                "newsletter_publication_senders",
            ],
        ),
        (
            "segments",
            &["newsletter_segments"],
            &[
                "newsletter_campaigns",
                "newsletter_templates",
                "newsletter_sequences",
                "newsletter_sequence_runs",
                "newsletter_recommendations",
                "newsletter_provider_accounts",
                "newsletter_domains",
                "newsletter_publication_senders",
                "newsletter_subscriber_imports",
            ],
        ),
        (
            "forms",
            &[],
            &[
                "newsletter_campaigns",
                "newsletter_subscribers",
                "newsletter_templates",
                "newsletter_segments",
                "newsletter_sequences",
                "newsletter_sequence_runs",
                "newsletter_recommendations",
                "newsletter_provider_accounts",
                "newsletter_domains",
                "newsletter_publication_senders",
                "newsletter_subscriber_imports",
            ],
        ),
        (
            "workflows",
            &["newsletter_sequences", "newsletter_sequence_runs"],
            &[
                "newsletter_campaigns",
                "newsletter_templates",
                "newsletter_segments",
                "newsletter_recommendations",
                "newsletter_provider_accounts",
                "newsletter_domains",
                "newsletter_publication_senders",
                "newsletter_subscriber_imports",
            ],
        ),
        (
            "sequences",
            &["newsletter_templates", "newsletter_sequences"],
            &[
                "newsletter_campaigns",
                "newsletter_subscribers",
                "newsletter_segments",
                "newsletter_recommendations",
                "newsletter_provider_accounts",
                "newsletter_domains",
                "newsletter_publication_senders",
                "newsletter_subscriber_imports",
            ],
        ),
        (
            "pages",
            &[],
            &[
                "newsletter_campaigns",
                "newsletter_subscribers",
                "newsletter_templates",
                "newsletter_segments",
                "newsletter_sequences",
                "newsletter_sequence_runs",
                "newsletter_recommendations",
                "newsletter_provider_accounts",
                "newsletter_domains",
                "newsletter_publication_senders",
                "newsletter_subscriber_imports",
            ],
        ),
        (
            "appearance",
            &[],
            &[
                "newsletter_campaigns",
                "newsletter_subscribers",
                "newsletter_templates",
                "newsletter_segments",
                "newsletter_sequences",
                "newsletter_sequence_runs",
                "newsletter_recommendations",
                "newsletter_provider_accounts",
                "newsletter_domains",
                "newsletter_publication_senders",
                "newsletter_subscriber_imports",
            ],
        ),
        (
            "recommendations",
            &["newsletter_recommendations"],
            &[
                "newsletter_campaigns",
                "newsletter_subscribers",
                "newsletter_templates",
                "newsletter_segments",
                "newsletter_sequences",
                "newsletter_sequence_runs",
                "newsletter_provider_accounts",
                "newsletter_domains",
                "newsletter_publication_senders",
                "newsletter_subscriber_imports",
            ],
        ),
        (
            "referrals",
            &["newsletter_subscribers"],
            &[
                "newsletter_campaigns",
                "newsletter_templates",
                "newsletter_segments",
                "newsletter_sequences",
                "newsletter_sequence_runs",
                "newsletter_recommendations",
                "newsletter_provider_accounts",
                "newsletter_domains",
                "newsletter_publication_senders",
                "newsletter_subscriber_imports",
            ],
        ),
        (
            "sending",
            &[
                "newsletter_provider_accounts",
                "newsletter_domains",
                "newsletter_publication_senders",
            ],
            &[
                "newsletter_campaigns",
                "newsletter_subscribers",
                "newsletter_templates",
                "newsletter_segments",
                "newsletter_sequences",
                "newsletter_sequence_runs",
                "newsletter_recommendations",
                "newsletter_subscriber_imports",
            ],
        ),
        (
            "domains",
            &["newsletter_provider_accounts", "newsletter_domains"],
            &[
                "newsletter_campaigns",
                "newsletter_subscribers",
                "newsletter_templates",
                "newsletter_segments",
                "newsletter_sequences",
                "newsletter_sequence_runs",
                "newsletter_recommendations",
                "newsletter_subscriber_imports",
            ],
        ),
        (
            "analytics",
            &["newsletter_subscribers", "newsletter_deliveries"],
            &[
                "newsletter_templates",
                "newsletter_segments",
                "newsletter_sequences",
                "newsletter_sequence_runs",
                "newsletter_recommendations",
                "newsletter_provider_accounts",
                "newsletter_domains",
                "newsletter_publication_senders",
                "newsletter_subscriber_imports",
            ],
        ),
        (
            "deliverability",
            &["newsletter_subscribers", "newsletter_deliveries"],
            &[
                "newsletter_templates",
                "newsletter_segments",
                "newsletter_sequences",
                "newsletter_sequence_runs",
                "newsletter_recommendations",
                "newsletter_provider_accounts",
                "newsletter_domains",
                "newsletter_publication_senders",
                "newsletter_subscriber_imports",
            ],
        ),
    ];

    for &(tab, required, forbidden) in cases {
        captured.lock().unwrap().clear();
        let response = app
            .get(format!(
                "/w/{workspace}/newsletters?publicationId={publication}&tab={tab}"
            ))
            .acting_as(&owner)
            .await;
        response.assert_ok();
        if tab == "overview" {
            response
                .assert_inertia()
                .equals("subscribers.current_page", 1)
                .has_count("subscribers.data", 0);
        }
        let queries = captured.lock().unwrap().clone();
        for table in required {
            assert!(
                queries.iter().any(|sql| sql.contains(table)),
                "tab={tab}: expected a query touching `{table}`, queries={queries:?}"
            );
        }
        for table in forbidden {
            assert!(
                !queries.iter().any(|sql| sql.contains(table)),
                "tab={tab}: must NOT query `{table}`, queries={queries:?}"
            );
        }
        // Overview joins newsletter_domains via senders::get, but must skip domains::list.
        if tab == "overview" {
            assert!(
                !queries.iter().any(|sql| sql.contains("FROM newsletter_domains")),
                "tab=overview: must skip domains::list query, queries={queries:?}"
            );
        }
        // Sequences counts runs inline via sequences::list, but must skip sequences::runs.
        if tab == "sequences" {
            assert!(
                !queries
                    .iter()
                    .any(|sql| sql.contains("FROM newsletter_sequence_runs r JOIN")),
                "tab=sequences: must skip sequences::runs query, queries={queries:?}"
            );
        }
        // Non-campaign tabs must never run the campaign listing query.
        if !matches!(tab, "issues" | "drafts") {
            assert!(
                !queries
                    .iter()
                    .any(|sql| sql.contains("FROM newsletter_campaigns c WHERE c.workspace_id")),
                "tab={tab}: must skip the newsletter_campaigns listing query"
            );
        }
    }

    Ok(())
}

#[laravel::test]
async fn on_demand_campaign_and_template_endpoints_enforce_authorization_and_return_full_bodies(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let (workspace, main_pub) = create_workspace(&app, &owner, "Lazy body auth").await?;
    db::table("workspace_memberships")
        .insert(values! { workspace_id: workspace, user_id: member.id, role: "member" })
        .await?;

    // Create a second publication to test publication isolation.
    app.post(format!("/w/{workspace}/newsletters/publications"))
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([("name", "Second publication")])
        .await
        .assert_redirect();
    let second_pub = db::table("newsletter_publications")
        .filter(col("workspace_id").eq(workspace))
        .filter(col("name").eq("Second publication"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("second publication");

    // Seed a large text draft, a block draft, and a large 60 KB template in main_pub.
    let large_body = format!("BEGIN-{}-END", "X".repeat(60_000));
    app.post(format!("/w/{workspace}/newsletters/campaigns?publicationId={main_pub}"))
        .acting_as(&member)
        .header("X-Inertia", "true")
        .form([("subject", "Large text draft"), ("body", large_body.as_str())])
        .await
        .assert_redirect();
    let text_draft_id = db::table("newsletter_campaigns")
        .filter(col("subject").eq("Large text draft"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("text draft");

    let block_doc = json!({
        "version": 1,
        "blocks": [
            { "type": "heading", "level": 2, "text": "Block heading" },
            { "type": "paragraph", "text": "Block paragraph body" }
        ]
    });
    app.post(format!("/w/{workspace}/newsletters/campaigns?publicationId={main_pub}"))
        .acting_as(&member)
        .json(json!({ "subject": "Block draft", "format": "blocks", "document": block_doc }))
        .await
        .assert_redirect();
    let block_draft_id = db::table("newsletter_campaigns")
        .filter(col("subject").eq("Block draft"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("block draft");

    let large_template_body = format!("TPL-START-{}-TPL-END", "T".repeat(60_000));
    app.post(format!("/w/{workspace}/newsletters/templates?publicationId={main_pub}"))
        .acting_as(&member)
        .form([
            ("name", "Weekly digest"),
            ("subject", "Digest subject"),
            ("body", large_template_body.as_str()),
        ])
        .await
        .assert_redirect();
    let template_id = db::table("newsletter_templates")
        .filter(col("name").eq("Weekly digest"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("template");

    // 1. Drafts list omits full bodies and block documents.
    app.get(format!(
        "/w/{workspace}/newsletters?publicationId={main_pub}&tab=drafts"
    ))
    .acting_as(&member)
    .await
    .assert_inertia()
    .equals("campaigns.data.0.body", "")
    .equals("campaigns.data.0.body_document", serde_json::Value::Null)
    .equals("campaigns.data.1.body", "")
    .equals("campaigns.data.1.body_document", serde_json::Value::Null);

    // 2. Templates list returns truncated body preview (<= 500 chars), not 60 KB.
    let templates_page = app
        .get(format!(
            "/w/{workspace}/newsletters?publicationId={main_pub}&tab=templates"
        ))
        .acting_as(&member)
        .await;
    let preview = templates_page
        .assert_inertia()
        .prop("templates.0.body")
        .and_then(|v| v.as_str())
        .expect("template preview")
        .to_owned();
    assert_eq!(preview.chars().count(), 500);
    assert!(preview.starts_with("TPL-START-"));

    // 3. Sequences tab returns template id and name with empty body.
    app.get(format!(
        "/w/{workspace}/newsletters?publicationId={main_pub}&tab=sequences"
    ))
    .acting_as(&member)
    .await
    .assert_inertia()
    .equals("templates.0.id", template_id)
    .equals("templates.0.name", "Weekly digest")
    .equals("templates.0.body", "");

    // 4. Overview tab detects saved templates (templates.len() == 1) without sending body.
    app.get(format!(
        "/w/{workspace}/newsletters?publicationId={main_pub}&tab=overview"
    ))
    .acting_as(&member)
    .await
    .assert_inertia()
    .has_count("templates", 1)
    .equals("templates.0.body", "");
    app.get(format!(
        "/w/{workspace}/newsletters?publicationId={second_pub}&tab=overview"
    ))
    .acting_as(&member)
    .await
    .assert_inertia()
    .has_count("templates", 0)
    .equals("subscribers", serde_json::Value::Null);

    // 5. On-demand campaign content endpoint returns full text & block documents for members/owners.
    let text_content: serde_json::Value = app
        .get(format!(
            "/w/{workspace}/newsletters/campaigns/{text_draft_id}/content?publicationId={main_pub}"
        ))
        .acting_as(&member)
        .await
        .assert_ok()
        .json();
    assert_eq!(text_content["body"], json!(large_body));
    assert_eq!(text_content["body_format"], json!("text"));

    let block_content: serde_json::Value = app
        .get(format!(
            "/w/{workspace}/newsletters/campaigns/{block_draft_id}/content?publicationId={main_pub}"
        ))
        .acting_as(&owner)
        .await
        .assert_ok()
        .json();
    assert_eq!(block_content["body_format"], json!("blocks"));
    assert_eq!(block_content["body_document"], block_doc);

    // 6. On-demand template endpoint returns full 60 KB template body.
    let full_template: serde_json::Value = app
        .get(format!(
            "/w/{workspace}/newsletters/templates/{template_id}?publicationId={main_pub}"
        ))
        .acting_as(&member)
        .await
        .assert_ok()
        .json();
    assert_eq!(full_template["subject"], json!("Digest subject"));
    assert_eq!(full_template["body"], json!(large_template_body));

    // 7. Publication isolation & outsider authorization checks (must return 404).
    app.get(format!(
        "/w/{workspace}/newsletters/campaigns/{text_draft_id}/content?publicationId={second_pub}"
    ))
    .acting_as(&owner)
    .await
    .assert_not_found();
    app.get(format!(
        "/w/{workspace}/newsletters/templates/{template_id}?publicationId={second_pub}"
    ))
    .acting_as(&owner)
    .await
    .assert_not_found();
    app.get(format!(
        "/w/{workspace}/newsletters/campaigns/{text_draft_id}/content?publicationId={main_pub}"
    ))
    .acting_as(&outsider)
    .await
    .assert_not_found();
    app.get(format!(
        "/w/{workspace}/newsletters/templates/{template_id}?publicationId={main_pub}"
    ))
    .acting_as(&outsider)
    .await
    .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn benchmark_seeded_publication_tabs(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let (workspace, publication) = create_workspace(&app, &owner, "Benchmark workspace").await?;

    let body_50kb = "A".repeat(50_000);
    let now = laravel::now().timestamp().as_second();
    let body_clone = body_50kb.clone();
    db::transaction(async move |tx| {
        for i in 0..100 {
            tx.query(
                "INSERT INTO newsletter_templates(workspace_id,publication_id,name,subject,body,created_at,updated_at)
                 VALUES($1,$2,$3,$4,$5,$6,$6)",
            )
            .bind(workspace)
            .bind(publication)
            .bind(format!("Template {i:03}"))
            .bind(format!("Template subject {i:03}"))
            .bind(&body_clone)
            .bind(now)
            .statement()
            .await?;
        }
        for i in 0..50 {
            tx.query(
                "INSERT INTO newsletter_campaigns(workspace_id,publication_id,subject,body,body_format,state,created_at,updated_at)
                 VALUES($1,$2,$3,$4,'text','queued',$5,$5)",
            )
            .bind(workspace)
            .bind(publication)
            .bind(format!("Issue {i:02}"))
            .bind(&body_clone)
            .bind(now)
            .statement()
            .await?;
        }
        Ok(())
    })
    .await?;

    let captured: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let listener_buf = Arc::clone(&captured);
    db::listen(move |info| {
        listener_buf.lock().unwrap().push(info.sql.clone());
    });

    for (tab, max_payload_bytes, max_newsletter_queries) in [
        ("issues", 100_000usize, 2usize),
        ("subscribers", 20_000usize, 3usize),
        ("templates", 120_000usize, 2usize),
        ("overview", 20_000usize, 4usize),
    ] {
        captured.lock().unwrap().clear();
        let response = app
            .get(format!(
                "/w/{workspace}/newsletters?publicationId={publication}&tab={tab}"
            ))
            .acting_as(&owner)
            .await;
        response.assert_ok();
        let payload_bytes = response.text().len();
        let queries = captured.lock().unwrap().clone();
        let newsletter_queries = queries.iter().filter(|sql| sql.contains("newsletter_")).count();
        assert!(
            payload_bytes < max_payload_bytes,
            "tab={tab}: expected payload < {max_payload_bytes} bytes, got {payload_bytes}"
        );
        assert!(
            newsletter_queries <= max_newsletter_queries,
            "tab={tab}: expected <= {max_newsletter_queries} newsletter queries, got {newsletter_queries}"
        );
    }

    Ok(())
}
