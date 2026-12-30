//! Regression tests for grouped count aggregations in newsletter segments, campaigns, and sequences.

use app::models::User;
use laravel::{
    db::{self, col},
    testing::prelude::*,
};

async fn create_workspace_and_publication(
    app: &Application,
    owner: &User,
    workspace_name: &str,
) -> laravel::Result<(uuid::Uuid, uuid::Uuid)> {
    app.post("/workspaces")
        .acting_as(owner)
        .json(json!({ "name": workspace_name }))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq(workspace_name))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("workspace");
    app.get(format!("/w/{workspace}/newsletters"))
        .acting_as(owner)
        .await
        .assert_inertia()
        .component("Newsletters");
    let publication = db::table("newsletter_publications")
        .filter(col("workspace_id").eq(workspace))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("main publication");
    Ok((workspace, publication))
}

#[laravel::test]
async fn segment_counts_handle_wildcards_zero_matches_and_publication_isolation(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let (workspace, publication) = create_workspace_and_publication(&app, &owner, "Segment counts workspace").await?;

    // Create a second publication in the same workspace to verify publication scoping.
    app.post(format!("/w/{workspace}/newsletters/publications"))
        .acting_as(&owner)
        .header("X-Inertia", "true")
        .form([("name", "Second publication")])
        .await
        .assert_redirect();
    let other_publication = db::table("newsletter_publications")
        .filter(col("workspace_id").eq(workspace))
        .filter(col("name").eq("Second publication"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("second publication");

    db::transaction(async move |tx| {
        // Main publication subscribers across statuses and consent_sources.
        for (email, status, source) in [
            ("a@example.test", "subscribed", "landing"),
            ("b@example.test", "subscribed", "landing"),
            ("c@example.test", "subscribed", "blog"),
            ("d@example.test", "pending", "landing"),
            ("e@example.test", "unsubscribed", "landing"),
            ("f@example.test", "unsubscribed", "import"),
        ] {
            tx.query(
                "INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at,status)
                 VALUES($1,$2,$3,$4,1700000000,$5)",
            )
            .bind(workspace)
            .bind(publication)
            .bind(email)
            .bind(source)
            .bind(status)
            .statement()
            .await?;
        }
        // Other publication subscriber that must NOT be counted in main publication segments.
        tx.query(
            "INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at,status)
             VALUES($1,$2,'other@example.test','landing',1700000000,'subscribed')",
        )
        .bind(workspace)
        .bind(other_publication)
        .statement()
        .await?;

        // Segments covering every wildcard/exact/zero-match combination.
        for (name, status, source) in [
            ("01-zero-match", Some("pending"), Some("nonexistent")),
            ("02-status-wildcard", None, Some("landing")),
            ("03-source-wildcard", Some("subscribed"), None),
            ("04-exact-match", Some("subscribed"), Some("landing")),
            ("05-unsubscribed-all", Some("unsubscribed"), None),
        ] {
            tx.query(
                "INSERT INTO newsletter_segments(workspace_id,publication_id,name,status,consent_source,created_at,updated_at)
                 VALUES($1,$2,$3,$4,$5,1700000000,1700000000)",
            )
            .bind(workspace)
            .bind(publication)
            .bind(name)
            .bind(status)
            .bind(source)
            .statement()
            .await?;
        }
        Ok(())
    })
    .await?;

    let response = app
        .get(format!(
            "/w/{workspace}/newsletters?publicationId={publication}&tab=segments"
        ))
        .acting_as(&owner)
        .await;
    let inertia = response.assert_inertia();
    let segments = inertia
        .prop("segments")
        .expect("segments prop")
        .as_array()
        .expect("segments array");

    let summary: Vec<(&str, i64)> = segments
        .iter()
        .map(|item| {
            (
                item["name"].as_str().expect("segment name"),
                item["subscriberCount"].as_i64().expect("subscriberCount"),
            )
        })
        .collect();

    assert_eq!(
        summary,
        vec![
            ("01-zero-match", 0),
            ("02-status-wildcard", 4),  // a, b (subscribed), d (pending), e (unsubscribed)
            ("03-source-wildcard", 3),  // a, b (landing), c (blog)
            ("04-exact-match", 2),      // a, b
            ("05-unsubscribed-all", 2), // e (landing), f (import)
        ]
    );
    Ok(())
}

#[laravel::test]
async fn campaign_list_and_detail_aggregate_mixed_delivery_states_and_paginate_accurately(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let (workspace, publication) = create_workspace_and_publication(&app, &owner, "Campaign counts workspace").await?;

    let (mixed_campaign_id, zero_delivery_campaign_id, all_campaign_ids) =
        db::transaction(async move |tx| {
            let mut sub_ids = Vec::new();
            for i in 0..9 {
                let row = tx
                    .query(
                        "INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at,status)
                         VALUES($1,$2,$3,'signup',1700000000,'subscribed') RETURNING id",
                    )
                    .bind(workspace)
                    .bind(publication)
                    .bind(format!("reader{i}@example.test"))
                    .select_one()
                    .await?
                    .expect("subscriber");
                sub_ids.push(row.try_get::<uuid::Uuid>("id")?);
            }

            // Insert 55 queued campaigns (exceeds PAGE_SIZE=50) to verify pagination parity.
            let mut campaign_ids = Vec::new();
            for i in 1..=55_i64 {
                let row = tx
                    .query(
                        "INSERT INTO newsletter_campaigns(workspace_id,publication_id,subject,body,revision,state,created_at,updated_at,is_automation)
                         VALUES($1,$2,$3,'Body',1,'queued',$4,$4,false) RETURNING id",
                    )
                    .bind(workspace)
                    .bind(publication)
                    .bind(format!("Issue {i:02}"))
                    .bind(1700000000 + i)
                    .select_one()
                    .await?
                    .expect("campaign");
                campaign_ids.push(row.try_get::<uuid::Uuid>("id")?);
            }

            // Campaign 0 (oldest, appears on page 2): 0 deliveries.
            let zero_id = campaign_ids[0];

            // Campaign 54 (newest, appears on page 1): mixed states across all 6 delivery states.
            let mixed_id = campaign_ids[54];
            let states = [
                "sent",
                "sent",
                "sent",
                "pending",
                "sending",
                "uncertain",
                "suppressed",
                "failed",
                "failed",
            ];
            for (sub_id, state) in sub_ids.iter().zip(states.iter()) {
                tx.query(
                    "INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,publication_id,state)
                     VALUES($1,$2,$3,$4)",
                )
                .bind(mixed_id)
                .bind(*sub_id)
                .bind(publication)
                .bind(*state)
                .statement()
                .await?;
            }

            // Campaign 1 (appears on page 2): 2 sent, 1 sending.
            for (sub_id, state) in [
                (sub_ids[0], "sent"),
                (sub_ids[1], "sent"),
                (sub_ids[2], "sending"),
            ] {
                tx.query(
                    "INSERT INTO newsletter_deliveries(campaign_id,subscriber_id,publication_id,state)
                     VALUES($1,$2,$3,$4)",
                )
                .bind(campaign_ids[1])
                .bind(sub_id)
                .bind(publication)
                .bind(state)
                .statement()
                .await?;
            }

            // Also insert a draft with 0 deliveries to ensure tab=drafts works cleanly.
            tx.query(
                "INSERT INTO newsletter_campaigns(workspace_id,publication_id,subject,body,revision,state,created_at,updated_at,is_automation)
                 VALUES($1,$2,'Empty Draft','Body',1,'draft',1700000100,1700000100,false)",
            )
            .bind(workspace)
            .bind(publication)
            .statement()
            .await?;

            Ok((mixed_id, zero_id, campaign_ids))
        })
        .await?;

    // Page 1 of issues (50 items, newest first).
    let page1_resp = app
        .get(format!(
            "/w/{workspace}/newsletters?publicationId={publication}&tab=issues&campaigns_page=1"
        ))
        .acting_as(&owner)
        .await;
    let page1 = page1_resp.assert_inertia();
    let p1_campaigns = page1.prop("campaigns").expect("campaigns prop");
    let p1_data = p1_campaigns["data"].as_array().expect("page 1 data");
    assert_eq!(p1_data.len(), 50);
    assert!(p1_campaigns["previous_page_url"].is_null());
    assert!(p1_campaigns["next_page_url"].is_string());

    let mixed_item = p1_data
        .iter()
        .find(|c| c["id"].as_str() == Some(&mixed_campaign_id.to_string()))
        .expect("mixed campaign on page 1");
    assert_eq!(mixed_item["sent"].as_i64(), Some(3));
    assert_eq!(mixed_item["pending"].as_i64(), Some(2)); // 1 pending + 1 sending
    assert_eq!(mixed_item["uncertain"].as_i64(), Some(1));
    assert_eq!(mixed_item["suppressed"].as_i64(), Some(1));
    assert_eq!(mixed_item["failed"].as_i64(), Some(2));

    // Page 2 of issues (remaining 5 items).
    let page2_resp = app
        .get(format!(
            "/w/{workspace}/newsletters?publicationId={publication}&tab=issues&campaigns_page=2"
        ))
        .acting_as(&owner)
        .await;
    let page2 = page2_resp.assert_inertia();
    let p2_campaigns = page2.prop("campaigns").expect("campaigns prop");
    let p2_data = p2_campaigns["data"].as_array().expect("page 2 data");
    assert_eq!(p2_data.len(), 5);
    assert!(p2_campaigns["previous_page_url"].is_string());
    assert!(p2_campaigns["next_page_url"].is_null());

    // Verify descending UUID order across page 1 + page 2 covers all 55 campaigns without duplicates.
    let mut returned_ids: Vec<uuid::Uuid> = p1_data
        .iter()
        .chain(p2_data.iter())
        .map(|c| uuid::Uuid::parse_str(c["id"].as_str().expect("id")).expect("uuid"))
        .collect();
    let mut expected_ids = all_campaign_ids.clone();
    expected_ids.sort_by(|a, b| b.cmp(a));
    assert_eq!(returned_ids, expected_ids);
    returned_ids.dedup();
    assert_eq!(returned_ids.len(), 55);

    // Zero-delivery campaign on page 2 must return 0 for all counts.
    let zero_item = p2_data
        .iter()
        .find(|c| c["id"].as_str() == Some(&zero_delivery_campaign_id.to_string()))
        .expect("zero-delivery campaign on page 2");
    assert_eq!(zero_item["sent"].as_i64(), Some(0));
    assert_eq!(zero_item["pending"].as_i64(), Some(0));
    assert_eq!(zero_item["uncertain"].as_i64(), Some(0));
    assert_eq!(zero_item["suppressed"].as_i64(), Some(0));
    assert_eq!(zero_item["failed"].as_i64(), Some(0));

    // Second campaign on page 2: 2 sent, 1 pending (from 'sending').
    let second_item = p2_data
        .iter()
        .find(|c| c["id"].as_str() == Some(&all_campaign_ids[1].to_string()))
        .expect("campaign 1 on page 2");
    assert_eq!(second_item["sent"].as_i64(), Some(2));
    assert_eq!(second_item["pending"].as_i64(), Some(1));
    assert_eq!(second_item["uncertain"].as_i64(), Some(0));
    assert_eq!(second_item["suppressed"].as_i64(), Some(0));
    assert_eq!(second_item["failed"].as_i64(), Some(0));

    // Verify newsletters::detail returns identical counts for both mixed and zero-delivery campaigns.
    app.get(format!("/w/{workspace}/newsletters/campaigns/{mixed_campaign_id}"))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("NewsletterCampaign")
        .equals("campaign.deliveries.sent", 3)
        .equals("campaign.deliveries.pending", 2)
        .equals("campaign.deliveries.uncertain", 1)
        .equals("campaign.deliveries.suppressed", 1)
        .equals("campaign.deliveries.failed", 2);

    app.get(format!(
        "/w/{workspace}/newsletters/campaigns/{zero_delivery_campaign_id}"
    ))
    .acting_as(&owner)
    .await
    .assert_inertia()
    .component("NewsletterCampaign")
    .equals("campaign.deliveries.sent", 0)
    .equals("campaign.deliveries.pending", 0)
    .equals("campaign.deliveries.uncertain", 0)
    .equals("campaign.deliveries.suppressed", 0)
    .equals("campaign.deliveries.failed", 0);

    Ok(())
}

#[laravel::test]
async fn sequence_list_aggregates_step_and_run_counts_with_zero_counts_and_ordering(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let (workspace, publication) = create_workspace_and_publication(&app, &owner, "Sequence counts workspace").await?;

    let expected_order = db::transaction(async move |tx| {
        let tpl = tx
            .query(
                "INSERT INTO newsletter_templates(workspace_id,publication_id,name,subject,body,created_at,updated_at)
                 VALUES($1,$2,'Welcome','Hi','Body',1700000000,1700000000) RETURNING id",
            )
            .bind(workspace)
            .bind(publication)
            .select_one()
            .await?
            .expect("template")
            .try_get::<uuid::Uuid>("id")?;

        let mut subs = Vec::new();
        for i in 0..3 {
            let sub = tx
                .query(
                    "INSERT INTO newsletter_subscribers(workspace_id,publication_id,email,consent_source,consented_at,status)
                     VALUES($1,$2,$3,'signup',1700000000,'subscribed') RETURNING id",
                )
                .bind(workspace)
                .bind(publication)
                .bind(format!("seqsub{i}@example.test"))
                .select_one()
                .await?
                .expect("sub")
                .try_get::<uuid::Uuid>("id")?;
            subs.push(sub);
        }

        // Sequence 1 (oldest): 0 steps, 0 runs.
        let seq_empty = tx
            .query(
                "INSERT INTO newsletter_sequences(workspace_id,publication_id,name,trigger,status,created_at,updated_at)
                 VALUES($1,$2,'Empty sequence','subscriber_confirmed','draft',1700000001,1700000001) RETURNING id",
            )
            .bind(workspace)
            .bind(publication)
            .select_one()
            .await?
            .expect("seq_empty")
            .try_get::<uuid::Uuid>("id")?;

        // Sequence 2 & 3 share the same created_at to test tie-breaking by id DESC.
        let seq_no_runs = tx
            .query(
                "INSERT INTO newsletter_sequences(workspace_id,publication_id,name,trigger,status,created_at,updated_at)
                 VALUES($1,$2,'Steps only','subscriber_confirmed','draft',1700000002,1700000002) RETURNING id",
            )
            .bind(workspace)
            .bind(publication)
            .select_one()
            .await?
            .expect("seq_no_runs")
            .try_get::<uuid::Uuid>("id")?;

        let seq_active = tx
            .query(
                "INSERT INTO newsletter_sequences(workspace_id,publication_id,name,trigger,status,created_at,updated_at)
                 VALUES($1,$2,'Active series','subscriber_confirmed','active',1700000002,1700000002) RETURNING id",
            )
            .bind(workspace)
            .bind(publication)
            .select_one()
            .await?
            .expect("seq_active")
            .try_get::<uuid::Uuid>("id")?;

        // Add 2 steps to seq_no_runs (0 runs).
        tx.query(
            "INSERT INTO newsletter_sequence_steps(sequence_id,publication_id,position,kind,template_id,delay_days,created_at)
             VALUES($1,$2,1,'email',$3,0,1700000002), ($1,$2,2,'wait',NULL,2,1700000002)",
        )
        .bind(seq_no_runs)
        .bind(publication)
        .bind(tpl)
        .statement()
        .await?;

        // Add 1 step and 3 runs to seq_active.
        tx.query(
            "INSERT INTO newsletter_sequence_steps(sequence_id,publication_id,position,kind,template_id,delay_days,created_at)
             VALUES($1,$2,1,'email',$3,0,1700000002)",
        )
        .bind(seq_active)
        .bind(publication)
        .bind(tpl)
        .statement()
        .await?;
        for sub in &subs {
            tx.query(
                "INSERT INTO newsletter_sequence_runs(workspace_id,publication_id,sequence_id,subscriber_id,status,current_step,started_at)
                 VALUES($1,$2,$3,$4,'running',1,1700000002)",
            )
            .bind(workspace)
            .bind(publication)
            .bind(seq_active)
            .bind(*sub)
            .statement()
            .await?;
        }

        let mut tied = vec![
            (seq_no_runs, "Steps only", 2_i64, 0_i64),
            (seq_active, "Active series", 1_i64, 3_i64),
        ];
        tied.sort_by_key(|a| std::cmp::Reverse(a.0));
        tied.push((seq_empty, "Empty sequence", 0_i64, 0_i64));
        Ok(tied)
    })
    .await?;

    let response = app
        .get(format!(
            "/w/{workspace}/newsletters?publicationId={publication}&tab=sequences"
        ))
        .acting_as(&owner)
        .await;
    let inertia = response.assert_inertia();
    let sequences = inertia
        .prop("sequences")
        .expect("sequences prop")
        .as_array()
        .expect("sequences array");

    let actual: Vec<(uuid::Uuid, &str, i64, i64)> = sequences
        .iter()
        .map(|s| {
            (
                uuid::Uuid::parse_str(s["id"].as_str().expect("id")).expect("uuid"),
                s["name"].as_str().expect("name"),
                s["stepCount"].as_i64().expect("stepCount"),
                s["runCount"].as_i64().expect("runCount"),
            )
        })
        .collect();

    assert_eq!(actual, expected_order);
    Ok(())
}
