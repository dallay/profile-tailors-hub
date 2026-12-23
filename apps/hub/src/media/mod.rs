//! An author owns a logical file. Only the exact bytes are shared inside a workspace.
use crate::publishing::{
    access::{self, Action},
    application::Author,
};
use image::{ImageFormat, ImageReader, Limits};
use laravel::db::{self, FromRow};
use media_dedup::ContentId;
use serde::Serialize;

#[derive(Serialize, FromRow)]
pub(crate) struct File {
    id: uuid::Uuid,
    name: String,
    size: i64,
    attached: bool,
}

/// Largest upload, in bytes.
pub(crate) const MAX_BYTES: u64 = 5 * 1024 * 1024;
/// Largest width or height, in pixels.
pub(crate) const MAX_PIXELS: u32 = 4096;
/// Image types the library accepts.
pub(crate) const TYPES: [&str; 2] = ["image/jpeg", "image/png"];

fn inspect(workspace: uuid::Uuid, bytes: &[u8]) -> Option<(ContentId, &'static str)> {
    let identity = ContentId::read(workspace, bytes, MAX_BYTES).ok()?;
    let format = image::guess_format(bytes).ok()?;
    let mime = match format {
        ImageFormat::Jpeg => TYPES[0],
        ImageFormat::Png => TYPES[1],
        _ => return None,
    };
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_PIXELS);
    limits.max_image_height = Some(MAX_PIXELS);
    limits.max_alloc = Some(64 * 1024 * 1024);
    let mut reader = ImageReader::with_format(std::io::Cursor::new(bytes), format);
    reader.limits(limits);
    reader.decode().ok()?;
    Some((identity, mime))
}

pub(crate) async fn upload(author: Author, name: String, bytes: Vec<u8>) -> laravel::Result<uuid::Uuid> {
    if name.trim().is_empty() || name.len() > 255 || name.contains(['/', '\\']) || name.chars().any(char::is_control) {
        return Err(laravel::abort(422));
    }
    db::transaction(async move |tx| access::authorize(tx, author, Action::UploadMedia).await.map(drop)).await?;
    let (identity, mime, bytes) = tokio::task::spawn_blocking(move || {
        let (id, mime) = inspect(author.workspace, &bytes)?;
        Some((id, mime, bytes))
    })
    .await
    .map_err(|_| laravel::abort(500))?
    .ok_or_else(|| laravel::abort(422))?;
    db::transaction(async move |tx| {
        // Membership, GC and uploads serialize on the same workspace lock.
        access::authorize(tx, author, Action::UploadMedia).await?;
        let existing = tx
            .query("SELECT content=$3 AS identical FROM media_blobs WHERE workspace_id=$1 AND digest=$2")
            .bind(identity.workspace_id())
            .bind(identity.digest())
            .bind(bytes.as_slice())
            .scalar::<bool>()
            .await?;
        match existing {
            Some(false) => return Err(laravel::abort(409)),
            Some(true) => {}
            None => {
                tx.query("INSERT INTO media_blobs(workspace_id,digest,content,mime) VALUES($1,$2,$3,$4)")
                    .bind(identity.workspace_id())
                    .bind(identity.digest())
                    .bind(bytes)
                    .bind(mime)
                    .statement()
                    .await?;
            }
        }
        tx.query(
            "INSERT INTO media_files(workspace_id,user_id,digest,name,created_by,updated_by) VALUES($1,$2,$3,$4,$2,$2) RETURNING id",
        )
            .bind(author.workspace)
            .bind(author.user)
            .bind(identity.digest())
            .bind(name)
            .scalar()
            .await?
            .ok_or_else(|| laravel::abort(500))
    })
    .await
}

pub(crate) async fn list(author: Author) -> laravel::Result<Vec<File>> {
    db::transaction(async move |tx| {
        access::authorize(tx, author, Action::View).await?;
        tx.query(
            "SELECT f.id,f.name,octet_length(b.content)::bigint AS size,
            EXISTS(SELECT FROM posts p WHERE p.media_id=f.id) AS attached
            FROM media_files f JOIN media_blobs b USING(workspace_id,digest)
            WHERE f.workspace_id=$1 AND f.user_id=$2 ORDER BY f.id DESC",
        )
        .bind(author.workspace)
        .bind(author.user)
        .select_as()
        .await
    })
    .await
}

pub(crate) async fn remove(author: Author, id: uuid::Uuid) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        let access = access::authorize(tx, author, Action::DeleteMedia).await?;
        let row = tx
            .query(
                "SELECT user_id,EXISTS(SELECT FROM posts WHERE media_id=$1) AS linked FROM media_files
             WHERE id=$1 AND workspace_id=$2",
            )
            .bind(id)
            .bind(author.workspace)
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        access.row(Action::DeleteMedia, row.try_get("user_id")?)?;
        let linked: bool = row.try_get("linked")?;
        if linked {
            return Err(laravel::abort(409));
        }
        tx.query("DELETE FROM media_files WHERE id=$1")
            .bind(id)
            .statement()
            .await?;
        Ok(())
    })
    .await
}

pub(crate) async fn content(author: Author, id: uuid::Uuid) -> laravel::Result<(Vec<u8>, String)> {
    db::transaction(async move |tx| {
        let access = access::authorize(tx, author, Action::ReadMedia).await?;
        // Decide on the file row first, so a denied request never reads the image bytes.
        let file = tx
            .query("SELECT user_id,digest FROM media_files WHERE workspace_id=$1 AND id=$2")
            .bind(author.workspace)
            .bind(id)
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        access.row(Action::ReadMedia, file.try_get("user_id")?)?;
        let blob = tx
            .query("SELECT content,mime FROM media_blobs WHERE workspace_id=$1 AND digest=$2")
            .bind(author.workspace)
            .bind(file.try_get::<String>("digest")?)
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        Ok((blob.try_get("content")?, blob.try_get("mime")?))
    })
    .await
}

use crate::publishing::now;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};

#[derive(Serialize, serde::Deserialize)]
struct ImageGrant {
    author: Author,
    file: uuid::Uuid,
    expires: i64,
}

pub(crate) fn grant(author: Author, file: uuid::Uuid) -> laravel::Result<String> {
    let token = laravel::crypt::encrypt(ImageGrant {
        author,
        file,
        expires: now() + 300,
    })?;
    Ok(URL_SAFE_NO_PAD.encode(token))
}

pub(crate) fn open_grant(token: &str) -> laravel::Result<(Author, uuid::Uuid)> {
    let data = URL_SAFE_NO_PAD.decode(token).map_err(|_| laravel::abort(404))?;
    let raw = std::str::from_utf8(&data).map_err(|_| laravel::abort(404))?;
    let grant: ImageGrant = laravel::crypt::decrypt(raw).map_err(|_| laravel::abort(404))?;
    if grant.expires <= now() || !grant.author.threads {
        return Err(laravel::abort(404));
    }
    Ok((grant.author, grant.file))
}

#[cfg(test)]
mod tests {
    use super::*;
    use laravel::testing::prelude::*;

    #[laravel::test(app = crate::testing::create)]
    async fn temporary_image_links_are_scoped_and_expire(app: Application) -> laravel::Result<()> {
        let user = crate::models::User::factory().create().await?;
        app.post("/workspaces")
            .acting_as(&user)
            .json(json!({"name":"Media"}))
            .await
            .assert_ok();
        let workspace = db::table("workspaces")
            .filter(db::col("name").eq("Media"))
            .value::<uuid::Uuid>("id")
            .await?
            .unwrap();
        let author = Author {
            workspace,
            user: user.id,
            threads: true,
        };
        let mut bytes = std::io::Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(1, 1)
            .write_to(&mut bytes, ImageFormat::Jpeg)
            .unwrap();
        let id = upload(author, "image.jpg".into(), bytes.into_inner()).await?;
        let path = format!("/delivery/images/{}", grant(author, id)?);
        app.get(&path)
            .await
            .assert_ok()
            .assert_header("content-type", "image/jpeg")
            .assert_header("referrer-policy", "no-referrer");
        app.get(format!("{path}a")).await.assert_not_found();
        app.travel(6.minutes());
        app.get(&path).await.assert_not_found();
        Ok(())
    }
}
