//! Slice P0-3 (`docs/architecture/newsletter-structured-content.md`): an issue body can be a
//! versioned block document, while every plain-text body keeps working byte for byte.

use app::{
    models::User,
    newsletters::ports::{DeliveryMode, MailError, MailReceipt, Mailer, OutboundMessage},
};
use laravel::{
    db::{self, col, values},
    testing::prelude::*,
};

#[path = "../database/migrations/2026_12_26_000000_newsletter_structured_content.rs"]
mod structured_content_migration;

const ROLLBACK: &str = include_str!("../database/rollbacks/newsletter_structured_content.sql");
const MIGRATION: &str = "2026_12_26_000000_newsletter_structured_content";
/// The rollback is for this migration only; inside the abandoned transaction, forget later ones.
const FORGET_LATER: &str = "DELETE FROM migrations WHERE migration > '2026_12_26_000000_newsletter_structured_content'";

struct Fixture {
    owner: User,
    member: User,
    workspace: uuid::Uuid,
    main: uuid::Uuid,
    second: uuid::Uuid,
}

async fn fixture(app: &Application, name: &str) -> laravel::Result<Fixture> {
    let owner = User::factory().create().await?;
    app.post("/workspaces")
        .acting_as(&owner)
        .json(json!({ "name": name }))
        .await
        .assert_ok();
    let workspace = db::table("workspaces")
        .filter(col("name").eq(name))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("workspace");
    let member = User::factory().create().await?;
    db::table("workspace_memberships")
        .insert(values! { workspace_id: workspace, user_id: member.id, role: "member" })
        .await?;
    for publication in ["Main letter", "Second letter"] {
        app.post(format!("/w/{workspace}/newsletters/publications"))
            .acting_as(&owner)
            .header("X-Inertia", "true")
            .form([("name", publication)])
            .await
            .assert_redirect();
    }
    let publication = async |name: &str| -> laravel::Result<uuid::Uuid> {
        Ok(db::table("newsletter_publications")
            .filter(col("workspace_id").eq(workspace))
            .filter(col("name").eq(name))
            .value::<uuid::Uuid>("id")
            .await?
            .expect("publication"))
    };
    let main = publication("Main letter").await?;
    let second = publication("Second letter").await?;
    Ok(Fixture {
        owner,
        member,
        workspace,
        main,
        second,
    })
}

async fn campaign_titled(workspace: uuid::Uuid, subject: &str) -> laravel::Result<Option<uuid::Uuid>> {
    db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(workspace))
        .filter(col("subject").eq(subject))
        .value::<uuid::Uuid>("id")
        .await
}

async fn stored(id: uuid::Uuid) -> laravel::Result<(String, String, Option<serde_json::Value>, i64)> {
    let row = db::transaction(async move |tx| {
        tx.query(
            "SELECT body, body_format, body_document::text AS document, revision FROM newsletter_campaigns WHERE id=$1",
        )
        .bind(id)
        .select_one()
        .await
    })
    .await?
    .expect("campaign row");
    let document: Option<String> = row.try_get("document")?;
    Ok((
        row.try_get("body")?,
        row.try_get("body_format")?,
        document.map(|text| serde_json::from_str(&text)).transpose()?,
        row.try_get("revision")?,
    ))
}

fn letter() -> serde_json::Value {
    json!({
        "version": 1,
        "blocks": [
            { "type": "heading", "level": 2, "text": "Synthetic weekly notes" },
            { "type": "paragraph", "text": "First line\nSecond line with <b>markup</b> & more" },
            { "type": "list", "ordered": false, "items": ["One", "Two"] },
            { "type": "quote", "text": "Quoted words" },
            { "type": "divider" },
            { "type": "code", "text": "let answer = 42;" },
            { "type": "image", "src": "https://images.example.test/cover.png", "alt": "A synthetic cover", "caption": "Cover" },
            { "type": "link", "label": "Read the archive", "href": "https://example.test/archive" },
            { "type": "button", "label": "Reply", "href": "mailto:editor@example.test" }
        ]
    })
}

const LETTER_TEXT: &str = "Synthetic weekly notes\n\nFirst line\nSecond line with <b>markup</b> & more\n\n- One\n- Two\n\n> Quoted words\n\n---\n\nlet answer = 42;\n\n[A synthetic cover] https://images.example.test/cover.png\nCover\n\nRead the archive: https://example.test/archive\n\nReply: mailto:editor@example.test";

#[laravel::test]
async fn a_block_document_saves_reloads_and_edits_as_the_same_issue(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "Blocks saved").await?;
    let workspace = f.workspace;
    let main = f.main;

    // Members prepare drafts (D3), so a member writes the structured draft.
    app.post(format!("/w/{workspace}/newsletters/campaigns?publicationId={main}"))
        .acting_as(&f.member)
        .json(json!({ "subject": "Block letter", "format": "blocks", "document": letter() }))
        .await
        .assert_redirect();
    let id = campaign_titled(workspace, "Block letter").await?.expect("saved");
    let (body, format, document, revision) = stored(id).await?;
    assert_eq!(format, "blocks");
    assert_eq!(document, Some(letter()), "the document is stored as sent");
    assert_eq!(
        body, LETTER_TEXT,
        "body holds the rendered plain text for every text reader"
    );
    assert_eq!(revision, 1);

    app.get(format!("/w/{workspace}/newsletters?publicationId={main}&tab=drafts"))
        .acting_as(&f.member)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("campaigns.data.0.id", id)
        .equals("campaigns.data.0.body_format", "blocks")
        .equals("campaigns.data.0.body_document", letter());

    let detail = app
        .get(format!("/w/{workspace}/newsletters/campaigns/{id}"))
        .acting_as(&f.owner)
        .await;
    detail
        .assert_ok()
        .assert_inertia()
        .component("NewsletterCampaign")
        .equals("campaign.format", "blocks")
        .equals("campaign.document", letter())
        .equals("campaign.preview.text", LETTER_TEXT)
        .has("campaign.preview.html")
        .has("campaign.preview.bytes");
    let page = detail.assert_inertia();
    let html = page
        .prop("campaign.preview.html")
        .and_then(|v| v.as_str())
        .expect("html")
        .to_owned();
    assert!(html.contains("<table role=\"presentation\""), "table-based email HTML");
    assert!(
        html.contains("Second line with &lt;b&gt;markup&lt;/b&gt; &amp; more"),
        "text is escaped, never markup"
    );
    assert!(!html.contains("<b>markup"), "no author markup reaches the HTML");
    let bytes = page
        .prop("campaign.preview.bytes")
        .and_then(|v| v.as_i64())
        .expect("bytes");
    assert_eq!(bytes, html.len() as i64, "the size gauge is the rendered HTML in bytes");

    let mut edited = letter();
    edited["blocks"][1]["text"] = json!("Edited paragraph");
    app.post(format!(
        "/w/{workspace}/newsletters/campaigns/{id}?publicationId={main}"
    ))
    .acting_as(&f.member)
    .json(json!({ "subject": "Block letter", "format": "blocks", "document": edited, "revision": 1 }))
    .await
    .assert_redirect();
    let (body, format, document, revision) = stored(id).await?;
    assert_eq!(
        (format.as_str(), revision),
        ("blocks", 2),
        "edited in place, not duplicated"
    );
    assert_eq!(document, Some(edited.clone()));
    assert!(body.contains("Edited paragraph") && !body.contains("Second line"));
    let total = db::table("newsletter_campaigns")
        .filter(col("workspace_id").eq(workspace))
        .count()
        .await?;
    assert_eq!(total, 1);

    // A stale revision still conflicts, as for text drafts.
    app.post(format!(
        "/w/{workspace}/newsletters/campaigns/{id}?publicationId={main}"
    ))
    .acting_as(&f.owner)
    .json(json!({ "subject": "Block letter", "format": "blocks", "document": letter(), "revision": 1 }))
    .await
    .assert_status(409);
    assert_eq!(stored(id).await?.2, Some(edited));
    Ok(())
}

#[derive(Default)]
struct RecordingMailer {
    texts: std::sync::Mutex<Vec<String>>,
}

impl Mailer for RecordingMailer {
    async fn deliver(&self, message: OutboundMessage, _mode: DeliveryMode) -> Result<MailReceipt, MailError> {
        self.texts.lock().unwrap().push(message.text);
        Ok(MailReceipt {
            provider_message_id: None,
        })
    }
}

#[laravel::test]
async fn plain_text_bodies_stay_byte_identical_and_deliver_as_before(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "Legacy text").await?;
    let workspace = f.workspace;
    let main = f.main;
    let legacy = "Line one\n\n  indented\tline <kept> & as typed";

    // The form the current editor posts, with no format at all.
    app.post(format!("/w/{workspace}/newsletters/campaigns?publicationId={main}"))
        .acting_as(&f.owner)
        .header("X-Inertia", "true")
        .form([("subject", "Text letter"), ("body", legacy)])
        .await
        .assert_redirect();
    let id = campaign_titled(workspace, "Text letter").await?.expect("saved");
    assert_eq!(stored(id).await?, (legacy.to_owned(), "text".to_owned(), None, 1));

    app.get(format!("/w/{workspace}/newsletters/campaigns/{id}"))
        .acting_as(&f.member)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("campaign.format", "text")
        .equals("campaign.document", serde_json::Value::Null)
        .equals("campaign.body", legacy)
        .equals("campaign.preview.text", legacy)
        .equals("campaign.preview.html", serde_json::Value::Null);

    // An explicit text save keeps the text format.
    app.post(format!(
        "/w/{workspace}/newsletters/campaigns/{id}?publicationId={main}"
    ))
    .acting_as(&f.owner)
    .json(json!({ "subject": "Text letter", "format": "text", "body": legacy, "revision": 1 }))
    .await
    .assert_redirect();
    assert_eq!(stored(id).await?, (legacy.to_owned(), "text".to_owned(), None, 2));

    // A row written the way the code before this change writes it is plain text.
    let raw = db::transaction(async move |tx| {
        let id: uuid::Uuid = tx
            .query("INSERT INTO newsletter_campaigns(workspace_id,publication_id,subject,body,created_at,updated_at) VALUES($1,$2,'Raw letter',$3,1,1) RETURNING id")
            .bind(workspace)
            .bind(main)
            .bind(legacy)
            .scalar()
            .await?
            .expect("raw id");
        Ok::<_, laravel::Error>(id)
    })
    .await?;
    assert_eq!(stored(raw).await?.1, "text");

    // Delivery sends the stored text exactly as before, for text and for block issues.
    app.post(format!("/w/{workspace}/newsletters/campaigns?publicationId={main}"))
        .acting_as(&f.owner)
        .json(json!({ "subject": "Block letter", "format": "blocks", "document": letter() }))
        .await
        .assert_redirect();
    let blocks = campaign_titled(workspace, "Block letter").await?.expect("saved");
    app.post(format!("/w/{workspace}/newsletters/subscribers?publicationId={main}"))
        .acting_as(&f.owner)
        .header("X-Inertia", "true")
        .form([
            ("email", "reader@example.test"),
            ("consent_source", "Synthetic signup"),
            ("confirmed", "true"),
        ])
        .await
        .assert_redirect();
    for (campaign, revision) in [(id, "2"), (blocks, "1")] {
        app.post(format!(
            "/w/{workspace}/newsletters/campaigns/{campaign}/send?publicationId={main}"
        ))
        .acting_as(&f.owner)
        .header("X-Inertia", "true")
        .form([("revision", revision)])
        .await
        .assert_redirect();
    }
    let mailer = RecordingMailer::default();
    while app::newsletters::delivery::deliver_one_with(&mailer).await? {}
    let texts = mailer.texts.lock().unwrap().clone();
    assert_eq!(texts.len(), 2);
    assert!(
        texts
            .iter()
            .any(|text| text.starts_with(&format!("{legacy}\n\nUnsubscribe: "))),
        "{texts:?}"
    );
    assert!(
        texts
            .iter()
            .any(|text| text.starts_with(&format!("{LETTER_TEXT}\n\nUnsubscribe: "))),
        "{texts:?}"
    );
    Ok(())
}

#[laravel::test]
async fn invalid_or_unsupported_documents_are_rejected_before_saving(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "Rejected blocks").await?;
    let workspace = f.workspace;
    let main = f.main;
    let url = format!("/w/{workspace}/newsletters/campaigns?publicationId={main}");
    let with_block = |block: serde_json::Value| json!({ "version": 1, "blocks": [block] });
    let huge = "x".repeat(60_000);
    let rejected = [
        json!({ "subject": "Bad", "format": "blocks" }),
        json!({ "subject": "Bad", "format": "html", "body": "<p>Hi</p>" }),
        json!({ "subject": "Bad", "format": "blocks", "document": { "version": 2, "blocks": [{ "type": "paragraph", "text": "Hi" }] } }),
        json!({ "subject": "Bad", "format": "blocks", "document": { "version": 1, "blocks": [] } }),
        json!({ "subject": "Bad", "format": "blocks", "document": with_block(json!({ "type": "script", "text": "alert(1)" })) }),
        json!({ "subject": "Bad", "format": "blocks", "document": with_block(json!({ "type": "iframe", "src": "https://example.test" })) }),
        json!({ "subject": "Bad", "format": "blocks", "document": with_block(json!({ "type": "video", "src": "https://example.test/v.mp4" })) }),
        json!({ "subject": "Bad", "format": "blocks", "document": with_block(json!({ "type": "paragraph", "text": "Hi", "html": "<b>" })) }),
        json!({ "subject": "Bad", "format": "blocks", "document": with_block(json!({ "type": "paragraph", "text": "  " })) }),
        json!({ "subject": "Bad", "format": "blocks", "document": with_block(json!({ "type": "paragraph", "text": "bell\u{7}" })) }),
        json!({ "subject": "Bad", "format": "blocks", "document": with_block(json!({ "type": "heading", "level": 1, "text": "Hi" })) }),
        json!({ "subject": "Bad", "format": "blocks", "document": with_block(json!({ "type": "list", "ordered": true, "items": [] })) }),
        json!({ "subject": "Bad", "format": "blocks", "document": with_block(json!({ "type": "image", "src": "https://example.test/a.png", "alt": "" })) }),
        json!({ "subject": "Bad", "format": "blocks", "document": with_block(json!({ "type": "image", "src": "http://example.test/a.png", "alt": "Cover" })) }),
        json!({ "subject": "Bad", "format": "blocks", "document": with_block(json!({ "type": "link", "label": "Go", "href": "javascript:alert(1)" })) }),
        json!({ "subject": "Bad", "format": "blocks", "document": with_block(json!({ "type": "button", "label": "Go", "href": "data:text/html,hi" })) }),
        json!({ "subject": "Bad", "format": "blocks", "document": with_block(json!({ "type": "link", "label": "Go", "href": "https://example.test/#a\u{0}b" })) }),
        json!({ "subject": "Bad", "format": "blocks", "document": with_block(json!({ "type": "image", "src": "https://example.test/a\u{7}b.png", "alt": "Cover" })) }),
        json!({ "subject": "Bad", "format": "blocks", "document": { "version": 1, "blocks": [
            { "type": "paragraph", "text": huge }, { "type": "paragraph", "text": huge }
        ] } }),
    ];
    for payload in rejected {
        app.post(&url)
            .acting_as(&f.owner)
            .json(payload.clone())
            .await
            .assert_status(422);
        assert_eq!(
            campaign_titled(workspace, "Bad").await?,
            None,
            "nothing saved for {payload}"
        );
    }

    // Through the Inertia form the rejection comes back as a field error, not a crash.
    app.post(&url)
        .acting_as(&f.owner)
        .header("X-Inertia", "true")
        .json(json!({ "subject": "Bad", "format": "blocks", "document": with_block(json!({ "type": "script" })) }))
        .await
        .assert_invalid(&["newsletter"]);
    assert_eq!(campaign_titled(workspace, "Bad").await?, None);

    // A valid document that renders over the limit says so on its own field, so the editor can
    // explain the size instead of a generic message.
    let long = "y".repeat(100_001);
    app.post(&url)
        .acting_as(&f.owner)
        .header("X-Inertia", "true")
        .json(json!({ "subject": "Bad", "format": "blocks", "document": with_block(json!({ "type": "paragraph", "text": long })) }))
        .await
        .assert_invalid(&["document"]);
    assert_eq!(campaign_titled(workspace, "Bad").await?, None);

    // A block issue never turns back into text, which would drop its structure.
    app.post(&url)
        .acting_as(&f.owner)
        .json(json!({ "subject": "Kept blocks", "format": "blocks", "document": letter() }))
        .await
        .assert_redirect();
    let id = campaign_titled(workspace, "Kept blocks").await?.expect("saved");
    app.post(format!(
        "/w/{workspace}/newsletters/campaigns/{id}?publicationId={main}"
    ))
    .acting_as(&f.owner)
    .json(json!({ "subject": "Kept blocks", "format": "text", "body": "Flattened", "revision": 1 }))
    .await
    .assert_status(422);
    app.post(format!(
        "/w/{workspace}/newsletters/campaigns/{id}?publicationId={main}"
    ))
    .acting_as(&f.owner)
    .json(json!({ "subject": "Kept blocks", "body": "Flattened", "revision": 1 }))
    .await
    .assert_status(422);
    assert_eq!(
        stored(id).await?,
        (LETTER_TEXT.to_owned(), "blocks".to_owned(), Some(letter()), 1)
    );

    // A text issue becomes blocks only when its author saves it as blocks.
    app.post(&url)
        .acting_as(&f.owner)
        .json(json!({ "subject": "Converted", "body": "First\n\nSecond" }))
        .await
        .assert_redirect();
    let converted = campaign_titled(workspace, "Converted").await?.expect("saved");
    let document = json!({ "version": 1, "blocks": [
        { "type": "paragraph", "text": "First" }, { "type": "paragraph", "text": "Second" }
    ] });
    app.post(format!(
        "/w/{workspace}/newsletters/campaigns/{converted}?publicationId={main}"
    ))
    .acting_as(&f.owner)
    .json(json!({ "subject": "Converted", "format": "blocks", "document": document, "revision": 1 }))
    .await
    .assert_redirect();
    assert_eq!(
        stored(converted).await?,
        ("First\n\nSecond".to_owned(), "blocks".to_owned(), Some(document), 2)
    );
    Ok(())
}

#[laravel::test]
async fn block_issues_stay_inside_their_workspace_publication_and_roles(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "Blocks isolated").await?;
    let other = fixture(&app, "Other blocks").await?;
    let workspace = f.workspace;
    app.post(format!("/w/{workspace}/newsletters/campaigns?publicationId={}", f.main))
        .acting_as(&f.member)
        .json(json!({ "subject": "Isolated", "format": "blocks", "document": letter() }))
        .await
        .assert_redirect();
    let id = campaign_titled(workspace, "Isolated").await?.expect("saved");
    let mut changed = letter();
    changed["blocks"][0]["text"] = json!("Changed by someone else");
    let update = json!({ "subject": "Isolated", "format": "blocks", "document": changed, "revision": 1 });

    // Another workspace's owner, under their own workspace or this one, and the wrong publication.
    app.post(format!(
        "/w/{}/newsletters/campaigns/{id}?publicationId={}",
        other.workspace, other.main
    ))
    .acting_as(&other.owner)
    .json(update.clone())
    .await
    .assert_not_found();
    app.post(format!(
        "/w/{workspace}/newsletters/campaigns/{id}?publicationId={}",
        f.main
    ))
    .acting_as(&other.owner)
    .json(update.clone())
    .await
    .assert_not_found();
    app.post(format!(
        "/w/{workspace}/newsletters/campaigns/{id}?publicationId={}",
        f.second
    ))
    .acting_as(&f.owner)
    .json(update.clone())
    .await
    .assert_not_found();
    app.get(format!("/w/{}/newsletters/campaigns/{id}", other.workspace))
        .acting_as(&other.owner)
        .await
        .assert_not_found();
    assert_eq!(stored(id).await?.2, Some(letter()), "nobody outside changed it");

    // Only an owner sends it, to a publication with a reader (an empty audience is a blocker).
    app.post(format!(
        "/w/{workspace}/newsletters/subscribers?publicationId={}",
        f.main
    ))
    .acting_as(&f.owner)
    .header("X-Inertia", "true")
    .form([
        ("email", "reader@example.test"),
        ("consent_source", "Synthetic signup"),
        ("confirmed", "true"),
    ])
    .await
    .assert_redirect();
    app.post(format!(
        "/w/{workspace}/newsletters/campaigns/{id}/send?publicationId={}",
        f.main
    ))
    .acting_as(&f.member)
    .json(json!({ "revision": 1 }))
    .await
    .assert_forbidden();
    app.post(format!(
        "/w/{workspace}/newsletters/campaigns/{id}/send?publicationId={}",
        f.main
    ))
    .acting_as(&f.owner)
    .json(json!({ "revision": 1 }))
    .await
    .assert_redirect();
    // A queued block issue is no longer editable.
    app.post(format!(
        "/w/{workspace}/newsletters/campaigns/{id}?publicationId={}",
        f.main
    ))
    .acting_as(&f.owner)
    .json(json!({ "subject": "Isolated", "format": "blocks", "document": letter(), "revision": 2 }))
    .await
    .assert_status(409);
    Ok(())
}

/// Runs `prepare` and the rollback in one transaction that is abandoned either way, and returns
/// the database's message.
async fn refused_rollback(prepare: &'static str) -> String {
    let outcome = db::transaction(async move |tx| {
        tx.query(FORGET_LATER).statement().await?;
        if !prepare.is_empty() {
            tx.query(prepare).statement().await?;
        }
        tx.query(ROLLBACK).statement().await?;
        Err::<(), _>(laravel::Error::msg("the rollback ran"))
    })
    .await;
    let error = outcome.expect_err("abandoned").to_string();
    error.split(" (Connection:").next().unwrap_or_default().to_owned()
}

#[laravel::test]
async fn the_rollback_keeps_text_bodies_and_the_migration_applies_again(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "Rollback text").await?;
    let workspace = f.workspace;
    let legacy = "Kept\n\nexactly";
    app.post(format!("/w/{workspace}/newsletters/campaigns?publicationId={}", f.main))
        .acting_as(&f.owner)
        .json(json!({ "subject": "Kept text", "body": legacy }))
        .await
        .assert_redirect();
    let id = campaign_titled(workspace, "Kept text").await?.expect("saved");

    let outcome = db::transaction(async move |tx| {
        tx.query(FORGET_LATER).statement().await?;
        tx.query(ROLLBACK).statement().await?;
        let columns = tx
            .query("SELECT count(*) FROM information_schema.columns WHERE table_name='newsletter_campaigns' AND column_name IN ('body_format','body_document')")
            .scalar::<i64>()
            .await?;
        assert_eq!(columns, Some(0), "columns dropped");
        let recorded = tx
            .query("SELECT count(*) FROM migrations WHERE migration=$1")
            .bind(MIGRATION)
            .scalar::<i64>()
            .await?;
        assert_eq!(recorded, Some(0), "so the next deploy applies it again");
        let body = tx
            .query("SELECT body FROM newsletter_campaigns WHERE id=$1")
            .bind(id)
            .scalar::<String>()
            .await?;
        assert_eq!(body.as_deref(), Some(legacy), "text kept byte for byte");

        // Redeploying applies the migration again and the row is plain text.
        structured_content_migration::migrate(tx).await?;
        let format = tx
            .query("SELECT body_format FROM newsletter_campaigns WHERE id=$1")
            .bind(id)
            .scalar::<String>()
            .await?;
        assert_eq!(format.as_deref(), Some("text"));
        Err::<(), _>(laravel::Error::msg("abandon the rollback"))
    })
    .await;
    let error = outcome.expect_err("abandoned").to_string();
    assert!(error.contains("abandon the rollback"), "{error}");
    assert_eq!(stored(id).await?.1, "text");
    Ok(())
}

#[laravel::test]
async fn the_rollback_refuses_to_drop_a_block_document(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "Rollback blocks").await?;
    let workspace = f.workspace;
    app.post(format!("/w/{workspace}/newsletters/campaigns?publicationId={}", f.main))
        .acting_as(&f.owner)
        .json(json!({ "subject": "Structured", "format": "blocks", "document": letter() }))
        .await
        .assert_redirect();
    let error = refused_rollback("").await;
    assert!(error.contains("block documents"), "{error}");
    Ok(())
}

#[laravel::test]
async fn the_rollback_refuses_after_a_later_migration_or_when_not_recorded(_app: Application) -> laravel::Result<()> {
    let later =
        refused_rollback("INSERT INTO migrations(migration,batch) VALUES('2026_12_27_000000_later_step',999)").await;
    assert!(later.contains("later migration"), "{later}");
    let missing =
        refused_rollback("DELETE FROM migrations WHERE migration='2026_12_26_000000_newsletter_structured_content'")
            .await;
    assert!(missing.contains("not recorded"), "{missing}");
    Ok(())
}

#[laravel::test]
async fn older_code_cannot_change_the_text_of_a_block_issue(app: Application) -> laravel::Result<()> {
    let f = fixture(&app, "Older code").await?;
    let workspace = f.workspace;
    app.post(format!("/w/{workspace}/newsletters/campaigns?publicationId={}", f.main))
        .acting_as(&f.owner)
        .json(json!({ "subject": "Guarded", "format": "blocks", "document": letter() }))
        .await
        .assert_redirect();
    let id = campaign_titled(workspace, "Guarded").await?.expect("saved");
    // The UPDATE the code before this change runs when it saves a draft.
    let outcome = db::transaction(async move |tx| {
        tx.query("UPDATE newsletter_campaigns SET subject='Guarded',body='Typed in the old editor',revision=revision+1,updated_at=2 WHERE id=$1")
            .bind(id)
            .statement()
            .await
    })
    .await;
    let error = outcome.expect_err("refused").to_string();
    assert!(error.contains("block document"), "{error}");
    assert_eq!(
        stored(id).await?,
        (LETTER_TEXT.to_owned(), "blocks".to_owned(), Some(letter()), 1)
    );
    Ok(())
}
