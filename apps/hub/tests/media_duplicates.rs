//! Library files that hold the exact same bytes for one author: they are listed as copies, and the
//! author keeps one while every post that used another moves to it.

mod support;

use app::models::User;
use laravel::{
    db::{self, col, values},
    http::client::Attachment,
    testing::prelude::*,
};
use support::create_workspace;

fn png(seed: u8) -> Vec<u8> {
    let mut buffer = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(2, 2, image::Rgb([seed, 0, 0])))
        .write_to(&mut buffer, image::ImageFormat::Png)
        .unwrap();
    buffer.into_inner()
}

struct Team {
    workspace: uuid::Uuid,
    owner: User,
    member: User,
}

async fn team(app: &Application, name: &str) -> laravel::Result<Team> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let workspace = create_workspace(app, &owner, name).await?;
    db::table("workspace_memberships")
        .insert(values! { workspace_id: workspace, user_id: member.id, role: "member" })
        .await?;
    Ok(Team {
        workspace,
        owner,
        member,
    })
}

async fn upload(app: &Application, user: &User, workspace: uuid::Uuid, seed: u8) -> laravel::Result<uuid::Uuid> {
    let response = app
        .post(format!("/w/{workspace}/media"))
        .acting_as(user)
        .attach("image", Attachment::from_data(png(seed), format!("image-{seed}.png")))
        .await;
    response.assert_ok();
    Ok(serde_json::from_value(response.json()["id"].clone())?)
}

/// A second file for the same bytes and author, as uploads made before they reused files left.
async fn copy_of(file: uuid::Uuid, name: &str) -> laravel::Result<uuid::Uuid> {
    db::transaction(async move |tx| {
        tx.query(
            "INSERT INTO media_files(workspace_id,user_id,digest,name,created_by,updated_by,visibility,
                provider,provider_id,credit_name,credit_url)
             SELECT workspace_id,user_id,digest,$2,created_by,updated_by,visibility,
                provider,provider_id,credit_name,credit_url FROM media_files WHERE id=$1 RETURNING id",
        )
        .bind(file)
        .bind(name)
        .scalar::<uuid::Uuid>()
        .await?
        .ok_or_else(|| laravel::abort(500))
    })
    .await
}

async fn save(
    app: &Application,
    user: &User,
    workspace: uuid::Uuid,
    key: &str,
    images: &[uuid::Uuid],
) -> laravel::Result<uuid::Uuid> {
    app.post(format!("/w/{workspace}/publishing/posts"))
        .acting_as(user)
        .json(json!({"request_key":key,"action":"save","body":key,"media_ids":images}))
        .await
        .assert_ok();
    Ok(db::table("posts")
        .filter(col("request_key").eq(key))
        .value::<uuid::Uuid>("id")
        .await?
        .expect("post"))
}

async fn images_of(post: uuid::Uuid) -> laravel::Result<Vec<uuid::Uuid>> {
    db::transaction(async move |tx| {
        tx.query("SELECT media_id FROM post_media WHERE post_id=$1 ORDER BY position")
            .bind(post)
            .select()
            .await?
            .into_iter()
            .map(|row| row.try_get("media_id"))
            .collect()
    })
    .await
}

async fn revision(post: uuid::Uuid) -> laravel::Result<i64> {
    Ok(db::table("posts")
        .filter(col("id").eq(post))
        .value::<i64>("revision")
        .await?
        .expect("revision"))
}

#[laravel::test]
async fn copies_are_listed_and_merging_moves_every_use_to_the_kept_file(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Copies").await?;
    let (ws, member) = (team.workspace, &team.member);
    let keep = upload(&app, member, ws, 1).await?;
    let copy = copy_of(keep, "image-1 (copy).png").await?;
    let other = upload(&app, member, ws, 2).await?;
    // One post uses only the copy, another both files of the pair.
    let only_copy = save(&app, member, ws, "only-copy", &[copy, other]).await?;
    let both = save(&app, member, ws, "both", &[copy, keep]).await?;
    db::table("posts")
        .filter(col("id").eq(only_copy))
        .update(values! { media_id: copy })
        .await?;

    let library = app.get(format!("/w/{ws}/media")).acting_as(member).await;
    library.assert_ok();
    for file in library.json()["files"].as_array().expect("files") {
        let expected = if file["id"] == json!(other) { 1 } else { 2 };
        assert_eq!(file["copies"], expected, "{file}");
    }
    let copies = app
        .get(format!("/w/{ws}/media/{keep}/duplicates"))
        .acting_as(member)
        .await;
    copies.assert_ok();
    assert_eq!(copies.json()["copies"].as_array().expect("copies").len(), 2);
    assert_eq!(copies.json()["copies"][1]["posts"], 2);

    let before = revision(only_copy).await?;
    app.post(format!("/w/{ws}/media/{keep}/merge"))
        .acting_as(member)
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json_path("removed", 1);

    assert_eq!(images_of(only_copy).await?, vec![keep, other]);
    assert_eq!(images_of(both).await?, vec![keep]);
    app.assert_database_has("posts", json!({"id":only_copy,"media_id":keep}))
        .await;
    app.assert_database_missing("media_files", json!({"id":copy})).await;
    app.assert_database_count("media_blobs", 2).await;
    // Someone still editing with the old images gets a conflict, not a missing image.
    assert!(revision(only_copy).await? > before);
    app.post(format!("/w/{ws}/publishing/posts"))
        .acting_as(member)
        .json(json!({"id":only_copy,"revision":before,"action":"save","body":"stale","media_ids":[copy]}))
        .await
        .assert_status(409);
    // Nothing left to merge.
    app.post(format!("/w/{ws}/media/{keep}/merge"))
        .acting_as(member)
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json_path("removed", 0);
    Ok(())
}

#[laravel::test]
async fn the_kept_file_inherits_a_copys_stock_credit(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Credit").await?;
    let keep = upload(&app, &team.member, team.workspace, 3).await?;
    let copy = copy_of(keep, "unsplash-abc.jpg").await?;
    db::table("media_files")
        .filter(col("id").eq(copy))
        .update(values! { provider: "unsplash", provider_id: "abc", credit_name: "Ana", credit_url: "https://unsplash.com/@ana" })
        .await?;
    app.post(format!("/w/{}/media/{keep}/merge", team.workspace))
        .acting_as(&team.member)
        .json(json!({}))
        .await
        .assert_ok();
    app.assert_database_has(
        "media_files",
        json!({"id":keep,"provider":"unsplash","provider_id":"abc","credit_name":"Ana"}),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn a_copy_in_a_post_being_sent_is_not_merged(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Sending").await?;
    let (ws, member) = (team.workspace, &team.member);
    let keep = upload(&app, member, ws, 4).await?;
    let copy = copy_of(keep, "copy.png").await?;
    let post = save(&app, member, ws, "in-flight", &[copy]).await?;
    db::table("publications")
        .filter(col("post_id").eq(post))
        .update(values! { state: "publishing", due_at: 1_i64 })
        .await?;
    app.post(format!("/w/{ws}/media/{keep}/merge"))
        .acting_as(member)
        .json(json!({}))
        .await
        .assert_status(409);
    assert_eq!(images_of(post).await?, vec![copy]);
    app.assert_database_has("media_files", json!({"id":copy})).await;
    Ok(())
}

#[laravel::test]
async fn only_the_author_or_an_owner_merges_and_other_copies_stay_separate(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Whose copies").await?;
    let (ws, member) = (team.workspace, &team.member);
    let colleague = User::factory().create().await?;
    db::table("workspace_memberships")
        .insert(values! { workspace_id: ws, user_id: colleague.id, role: "member" })
        .await?;
    let keep = upload(&app, member, ws, 5).await?;
    let copy = copy_of(keep, "copy.png").await?;
    // The same bytes from another member, and a private copy: neither is in the group.
    let theirs = upload(&app, &colleague, ws, 5).await?;
    let private = copy_of(keep, "private.png").await?;
    db::table("media_files")
        .filter(col("id").eq(private))
        .update(values! { visibility: "private" })
        .await?;

    app.post(format!("/w/{ws}/media/{keep}/merge"))
        .acting_as(&colleague)
        .json(json!({}))
        .await
        .assert_forbidden();
    app.assert_database_has("media_files", json!({"id":copy})).await;

    app.post(format!("/w/{ws}/media/{keep}/merge"))
        .acting_as(&team.owner)
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json_path("removed", 1);
    app.assert_database_missing("media_files", json!({"id":copy})).await;
    app.assert_database_has("media_files", json!({"id":theirs})).await;
    app.assert_database_has("media_files", json!({"id":private})).await;

    let stranger = User::factory().create().await?;
    app.get(format!("/w/{ws}/media/{keep}/duplicates"))
        .acting_as(&stranger)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn a_listing_shows_at_most_a_hundred_copies_and_a_merge_still_takes_them_all(
    app: Application,
) -> laravel::Result<()> {
    let team = team(&app, "Many copies").await?;
    let ws = team.workspace;
    let first = upload(&app, &team.member, ws, 9).await?;
    for n in 0..104 {
        copy_of(first, &format!("copy-{n}.png")).await?;
    }
    let newest = db::transaction(async move |tx| {
        tx.query("SELECT id FROM media_files WHERE workspace_id=$1 ORDER BY id DESC LIMIT 1")
            .bind(ws)
            .scalar::<uuid::Uuid>()
            .await
    })
    .await?
    .expect("a copy");
    let copies = app
        .get(format!("/w/{ws}/media/{first}/duplicates"))
        .acting_as(&team.member)
        .await;
    copies.assert_ok();
    assert_eq!(copies.json()["copies"].as_array().expect("copies").len(), 100);

    // The copy with the greatest id sorts past the first hundred, yet its own listing offers it.
    let copies = app
        .get(format!("/w/{ws}/media/{newest}/duplicates"))
        .acting_as(&team.member)
        .await;
    copies.assert_ok();
    let listed = copies.json()["copies"].as_array().expect("copies").clone();
    assert_eq!(listed.len(), 100);
    assert!(
        listed.iter().any(|copy| copy["id"] == json!(newest)),
        "the requested file is listed"
    );
    let ids: Vec<String> = listed
        .iter()
        .map(|copy| copy["id"].as_str().unwrap().to_owned())
        .collect();
    assert!(ids.windows(2).all(|pair| pair[0] < pair[1]), "oldest first");

    let keep = newest;
    app.post(format!("/w/{ws}/media/{keep}/merge"))
        .acting_as(&team.member)
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json_path("removed", 104);
    Ok(())
}

#[laravel::test]
async fn merging_is_throttled(app: Application) -> laravel::Result<()> {
    let team = team(&app, "Merge throttle").await?;
    let ws = team.workspace;
    let keep = upload(&app, &team.member, ws, 10).await?;
    for _ in 0..20 {
        app.post(format!("/w/{ws}/media/{keep}/merge"))
            .acting_as(&team.member)
            .json(json!({}))
            .await
            .assert_ok();
    }
    app.post(format!("/w/{ws}/media/{keep}/merge"))
        .acting_as(&team.member)
        .json(json!({}))
        .await
        .assert_status(429);
    Ok(())
}
