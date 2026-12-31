//! Moving legacy idea posts into the content garden. The test undoes the migration's schema
//! inside a transaction, writes ideas the way the previous release did, applies the migration
//! again and checks what it moved. The transaction is abandoned, so the schema other tests use
//! never changes.

mod support;

use app::models::User;
use laravel::{
    db::{self, col},
    http::client::Attachment,
    testing::prelude::*,
};
use support::create_workspace;

#[path = "../database/migrations/2027_01_03_000000_ideas.rs"]
mod ideas_migration;

const UNDO: [&str; 7] = [
    "DROP TABLE idea_tag_links, idea_tags, idea_media, ideas, idea_groups",
    "DROP TRIGGER workspaces_idea_groups ON workspaces",
    "DROP FUNCTION idea_default_groups()",
    "DROP TRIGGER ideas_member_removed ON workspace_memberships",
    "DROP FUNCTION ideas_member_removed()",
    "ALTER TABLE social_transfers DROP CONSTRAINT social_transfers_entity_check",
    "ALTER TABLE social_transfers ADD CONSTRAINT social_transfers_entity_check CHECK (entity IN ('post','media'))",
];

fn png() -> Vec<u8> {
    let mut buffer = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(2, 2, image::Rgb([9, 99, 199])))
        .write_to(&mut buffer, image::ImageFormat::Png)
        .unwrap();
    buffer.into_inner()
}

#[laravel::test]
async fn legacy_ideas_move_to_the_garden_with_their_ids_images_and_transfer_audit(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = create_workspace(&app, &owner, "Legacy garden").await?;
    app.post(format!("/w/{workspace}/media"))
        .acting_as(&owner)
        .attach("image", Attachment::from_data(png(), "legacy.png".to_owned()))
        .await
        .assert_ok();
    let image = db::table("media_files")
        .filter(col("name").eq("legacy.png"))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("image");
    for (key, media) in [("legacy-idea", vec![image]), ("legacy-draft", vec![])] {
        app.post(format!("/w/{workspace}/publishing/posts"))
            .acting_as(&owner)
            .json(json!({"action":"save","request_key":key,"body":format!("Body {key}"),"media_ids":media}))
            .await
            .assert_ok();
    }
    let id_of = async |key: &str| -> laravel::Result<uuid::Uuid> {
        Ok(db::table("posts")
            .filter(col("request_key").eq(key))
            .value::<uuid::Uuid>("id")
            .await?
            .expect("post"))
    };
    let (idea, draft) = (id_of("legacy-idea").await?, id_of("legacy-draft").await?);
    let author = owner.id;

    let outcome = db::transaction(async move |tx| {
        for statement in UNDO {
            tx.query(statement).statement().await?;
        }
        tx.query("UPDATE posts SET idea=true, visibility='private', revision=3 WHERE id=$1")
            .bind(idea)
            .statement()
            .await?;
        let request = tx
            .query(
                "INSERT INTO social_transfer_requests(workspace_id,author_id,posts,ideas,media,status,preview,requested_at)
                 VALUES($1,$2,true,true,false,'applied','{}',0) RETURNING id",
            )
            .bind(workspace)
            .bind(author)
            .scalar::<uuid::Uuid>()
            .await?
            .expect("request");
        tx.query(
            "INSERT INTO social_transfers(request_id,entity,entity_id,previous_visibility,revision,moved_at)
             VALUES($1,'post',$2,'private',3,0),($1,'post',$3,'private',1,0)",
        )
        .bind(request)
        .bind(idea)
        .bind(draft)
        .statement()
        .await?;

        ideas_migration::migrate(tx).await?;

        let moved = tx
            .query(
                "SELECT visibility,body,revision,created_by,group_id IS NULL AS unassigned,request_key FROM ideas WHERE id=$1",
            )
            .bind(idea)
            .select_one()
            .await?
            .expect("the idea keeps its id");
        assert_eq!(moved.try_get::<String>("visibility")?, "private");
        assert_eq!(moved.try_get::<String>("body")?, "Body legacy-idea");
        assert_eq!(moved.try_get::<i64>("revision")?, 3);
        assert_eq!(moved.try_get::<uuid::Uuid>("created_by")?, author);
        assert!(moved.try_get::<bool>("unassigned")?);
        assert_eq!(moved.try_get::<String>("request_key")?, "legacy-idea");
        let media = tx
            .query("SELECT media_id FROM idea_media WHERE idea_id=$1")
            .bind(idea)
            .scalar::<uuid::Uuid>()
            .await?;
        assert_eq!(media, Some(image));
        let entities = tx
            .query("SELECT string_agg(entity, ',' ORDER BY entity) FROM social_transfers WHERE request_id=$1")
            .bind(request)
            .scalar::<String>()
            .await?;
        assert_eq!(entities.as_deref(), Some("idea,post"));
        let posts = tx
            .query("SELECT string_agg(id::text, ',') FROM posts WHERE workspace_id=$1")
            .bind(workspace)
            .scalar::<String>()
            .await?;
        assert_eq!(posts, Some(draft.to_string()), "only the draft stays a post");
        let groups = tx
            .query("SELECT count(*) FROM idea_groups WHERE workspace_id=$1")
            .bind(workspace)
            .scalar::<i64>()
            .await?;
        assert_eq!(groups, Some(3), "existing workspaces get the starting columns");
        Err::<(), _>(laravel::Error::msg("abandon the migration"))
    })
    .await;
    let error = outcome.expect_err("abandoned").to_string();
    assert!(error.contains("abandon the migration"), "{error}");
    app.assert_database_has("posts", json!({"id":idea})).await;
    Ok(())
}
