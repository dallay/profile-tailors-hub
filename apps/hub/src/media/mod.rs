//! A logical file has an author and is shared with the workspace or private to that author.
//! The exact bytes are stored once per workspace.
pub(crate) mod duplicates;
pub(crate) mod unsplash;

use crate::publishing::{
    access::{self, Access, Action, Row},
    application::Author,
};
use image::{ImageFormat, ImageReader, Limits};
use laravel::db::{self, FromRow};
use media_dedup::ContentId;
use serde::Serialize;

#[derive(Serialize, FromRow)]
pub(crate) struct Listed {
    id: uuid::Uuid,
    name: String,
    size: i64,
    attached: bool,
    visibility: String,
    /// The uploader's display name; attribution only.
    author: String,
    /// Where an imported image came from and whom to credit, as the provider requires.
    provider: Option<String>,
    credit_name: Option<String>,
    credit_url: Option<String>,
    /// How many of the author's files with the same visibility hold these exact bytes. More than
    /// one means duplicates from before uploads reused files; the author may merge them.
    copies: i64,
    #[serde(skip)]
    created_by: uuid::Uuid,
}

/// An image in the library, with what the reader may do to it.
#[derive(Serialize)]
pub(crate) struct File {
    #[serde(flatten)]
    file: Listed,
    mine: bool,
    can_delete: bool,
}

impl File {
    fn new(access: Access, actor: uuid::Uuid, file: Listed) -> Self {
        let row = Row::stored(file.created_by, &file.visibility);
        Self {
            mine: file.created_by == actor,
            can_delete: access.allows(Action::DeleteMedia, row),
            file,
        }
    }
}

/// Reads the author and visibility of an image in `workspace`, answering 404 when there is none.
async fn row(tx: &mut db::Transaction<'_>, workspace: uuid::Uuid, id: uuid::Uuid) -> laravel::Result<(Row, String)> {
    let found = tx
        .query("SELECT created_by,visibility,digest FROM media_files WHERE workspace_id=$1 AND id=$2")
        .bind(workspace)
        .bind(id)
        .select_one()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let row = Row::stored(found.try_get("created_by")?, &found.try_get::<String>("visibility")?);
    Ok((row, found.try_get("digest")?))
}

/// Image ids from a comma-separated SQL aggregate, in order. A missing aggregate is no images.
pub(crate) fn ids(list: Option<String>) -> Vec<uuid::Uuid> {
    list.iter()
        .flat_map(|list| list.split(','))
        .filter_map(|id| uuid::Uuid::parse_str(id).ok())
        .collect()
}

pub(crate) fn serialize_ids<S: serde::Serializer>(list: &Option<String>, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(ids(list.clone()))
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

/// The stock provider an imported image came from, and the photographer it credits.
pub(crate) struct Credit {
    pub provider: &'static str,
    pub provider_id: String,
    pub name: String,
    pub url: String,
}

#[cfg(test)]
pub(crate) async fn upload(author: Author, name: String, bytes: Vec<u8>) -> laravel::Result<uuid::Uuid> {
    Ok(store(author, name, bytes, None).await?.id)
}

/// The library file an upload resolved to.
#[derive(Serialize)]
pub(crate) struct Stored {
    pub id: uuid::Uuid,
    /// The author already had these exact bytes, so their existing file was returned.
    pub duplicate: bool,
}

pub(crate) async fn store(
    author: Author,
    name: String,
    bytes: Vec<u8>,
    credit: Option<Credit>,
) -> laravel::Result<Stored> {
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
            Some(true) => {
                // The same author uploading the same bytes again gets the file they already have,
                // so the library never lists one image twice. Only a shared file is reused: that
                // is what a new upload would be, and a private one could not go on shared posts.
                // Another member's copy stays theirs: each author owns and deletes their own.
                let own = tx
                    .query(
                        "SELECT id,provider FROM media_files
                         WHERE workspace_id=$1 AND created_by=$2 AND digest=$3 AND visibility='workspace'
                         ORDER BY id LIMIT 1",
                    )
                    .bind(author.workspace)
                    .bind(author.user)
                    .bind(identity.digest())
                    .select_one()
                    .await?;
                if let Some(own) = own {
                    let id: uuid::Uuid = own.try_get("id")?;
                    // An image first uploaded by hand and later picked on Unsplash gains the
                    // photographer's credit, which the provider requires wherever it is shown.
                    if let Some(credit) = credit.as_ref().filter(|_| own.try_get::<Option<String>>("provider").ok().flatten().is_none()) {
                        tx.query(
                            "UPDATE media_files SET provider=$2,provider_id=$3,credit_name=$4,credit_url=$5,updated_by=$6
                             WHERE id=$1",
                        )
                        .bind(id)
                        .bind(credit.provider)
                        .bind(credit.provider_id.as_str())
                        .bind(credit.name.as_str())
                        .bind(credit.url.as_str())
                        .bind(author.user)
                        .statement()
                        .await?;
                    }
                    return Ok(Stored { id, duplicate: true });
                }
            }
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
            "INSERT INTO media_files(workspace_id,user_id,digest,name,created_by,updated_by,visibility,
                provider,provider_id,credit_name,credit_url)
             VALUES($1,$2,$3,$4,$2,$2,'workspace',$5,$6,$7,$8) RETURNING id",
        )
        .bind(author.workspace)
        .bind(author.user)
        .bind(identity.digest())
        .bind(name)
        .bind(credit.as_ref().map(|credit| credit.provider))
        .bind(credit.as_ref().map(|credit| credit.provider_id.as_str()))
        .bind(credit.as_ref().map(|credit| credit.name.as_str()))
        .bind(credit.as_ref().map(|credit| credit.url.as_str()))
        .scalar()
        .await?
        .map(|id| Stored { id, duplicate: false })
        .ok_or_else(|| laravel::abort(500))
    })
    .await
}

/// A bounded collection page. Selected metadata is retrieved separately so editing a post with
/// an older attachment never requires fetching every file between it and the first page.
#[derive(Serialize)]
pub(crate) struct Page {
    files: Vec<File>,
    next_cursor: Option<uuid::Uuid>,
    selected: Option<File>,
}

const PAGE_SIZE: usize = 50;

pub(crate) async fn list(
    author: Author,
    after: Option<uuid::Uuid>,
    selected: Option<uuid::Uuid>,
) -> laravel::Result<Page> {
    db::transaction(async move |tx| {
        let access = access::authorize_read(tx, author).await?;
        // Bound the file rows before their metadata joins. The per-file LIMIT 1 uses the existing
        // post_media_media and idea_media_media indexes instead of hashing every post just to mark a small
        // page as in use.
        let mut files = tx
            .query(
                "SELECT f.id,f.name,octet_length(b.content)::bigint AS size,
            COALESCE(a.attached,false) AS attached,f.visibility,f.created_by,u.name AS author,
            f.provider,f.credit_name,f.credit_url,c.copies
            FROM (SELECT id,workspace_id,digest,name,visibility,created_by,provider,credit_name,credit_url FROM media_files
                WHERE workspace_id=$1 AND (visibility='workspace' OR created_by=$2)
                    AND ($3::uuid IS NULL OR id<$3) ORDER BY id DESC LIMIT $4) f
            JOIN media_blobs b USING(workspace_id,digest) JOIN users u ON u.id=f.created_by
            LEFT JOIN LATERAL (SELECT TRUE AS attached FROM post_media p WHERE p.media_id=f.id
                UNION ALL SELECT TRUE FROM post_thread_item_media t WHERE t.media_id=f.id
                UNION ALL SELECT TRUE FROM idea_media i WHERE i.media_id=f.id LIMIT 1) a ON TRUE
            LEFT JOIN LATERAL (SELECT count(*) AS copies FROM media_files d
                WHERE d.workspace_id=f.workspace_id AND d.digest=f.digest
                    AND d.created_by=f.created_by AND d.visibility=f.visibility) c ON TRUE
            ORDER BY f.id DESC",
            )
            .bind(author.workspace)
            .bind(author.user)
            .bind(after)
            .bind((PAGE_SIZE + 1) as i64)
            .select_as::<Listed>()
            .await?;
        let has_more = files.len() > PAGE_SIZE;
        files.truncate(PAGE_SIZE);
        let next_cursor = if has_more {
            files.last().map(|file| file.id)
        } else {
            None
        };
        // Both a missing file and one outside the actor's visible rows yield no metadata.
        // The optional selection is not part of the cursor or the page's size.
        let selected = match selected {
            Some(id) => tx
                .query(
                    "SELECT f.id,f.name,octet_length(b.content)::bigint AS size,
            COALESCE(a.attached,false) AS attached,f.visibility,f.created_by,u.name AS author,
            f.provider,f.credit_name,f.credit_url,c.copies
            FROM media_files f JOIN media_blobs b USING(workspace_id,digest) JOIN users u ON u.id=f.created_by
            LEFT JOIN LATERAL (SELECT TRUE AS attached FROM post_media p WHERE p.media_id=f.id
                UNION ALL SELECT TRUE FROM post_thread_item_media t WHERE t.media_id=f.id
                UNION ALL SELECT TRUE FROM idea_media i WHERE i.media_id=f.id LIMIT 1) a ON TRUE
            LEFT JOIN LATERAL (SELECT count(*) AS copies FROM media_files d
                WHERE d.workspace_id=f.workspace_id AND d.digest=f.digest
                    AND d.created_by=f.created_by AND d.visibility=f.visibility) c ON TRUE
            WHERE f.workspace_id=$1 AND (f.visibility='workspace' OR f.created_by=$2) AND f.id=$3",
                )
                .bind(author.workspace)
                .bind(author.user)
                .bind(id)
                .select_as::<Listed>()
                .await?
                .into_iter()
                .next()
                .map(|file| File::new(access, author.user, file)),
            None => None,
        };
        Ok(Page {
            files: files
                .into_iter()
                .map(|file| File::new(access, author.user, file))
                .collect(),
            next_cursor,
            selected,
        })
    })
    .await
}

pub(crate) async fn remove(author: Author, id: uuid::Uuid) -> laravel::Result<()> {
    db::transaction(async move |tx| {
        let access = access::authorize(tx, author, Action::DeleteMedia).await?;
        let (file, _) = row(tx, author.workspace, id).await?;
        access.row(Action::DeleteMedia, file)?;
        let linked = tx
            .query("SELECT EXISTS(SELECT FROM post_media WHERE media_id=$1) OR EXISTS(SELECT FROM post_thread_item_media WHERE media_id=$1) OR EXISTS(SELECT FROM idea_media WHERE media_id=$1)")
            .bind(id)
            .scalar::<bool>()
            .await?;
        if linked == Some(true) {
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

/// Maximum number of blobs loaded in a single transaction (at most 5 * MAX_BYTES = 25 MiB).
pub(crate) const CONTENT_BATCH_SIZE: usize = 5;

pub(crate) async fn content(author: Author, id: uuid::Uuid) -> laravel::Result<(Vec<u8>, String)> {
    db::transaction(async move |tx| {
        let access = access::authorize(tx, author, Action::ReadMedia).await?;
        // Decide on the file row first, so a denied request never reads the image bytes.
        let (file, digest) = row(tx, author.workspace, id).await?;
        access.row(Action::ReadMedia, file)?;
        let blob = tx
            .query("SELECT content,mime FROM media_blobs WHERE workspace_id=$1 AND digest=$2")
            .bind(author.workspace)
            .bind(digest)
            .select_one()
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        Ok((blob.try_get("content")?, blob.try_get("mime")?))
    })
    .await
}

/// Authorizes once and loads up to [`CONTENT_BATCH_SIZE`] blobs in a single transaction,
/// preserving the input order of `ids`.
pub(crate) async fn contents(author: Author, ids: &[uuid::Uuid]) -> laravel::Result<Vec<(Vec<u8>, String)>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    if ids.len() > CONTENT_BATCH_SIZE {
        return Err(laravel::abort(422));
    }
    let ids = ids.to_vec();
    db::transaction(async move |tx| {
        let access = access::authorize(tx, author, Action::ReadMedia).await?;
        let id_list = ids.iter().map(uuid::Uuid::to_string).collect::<Vec<_>>().join(",");
        let rows = tx
            .query(
                "SELECT id,created_by,visibility,digest FROM media_files
                 WHERE workspace_id=$1 AND id=ANY(string_to_array($2,',')::uuid[])",
            )
            .bind(author.workspace)
            .bind(id_list)
            .select()
            .await?;

        let mut files = std::collections::HashMap::with_capacity(rows.len());
        for found in rows {
            let id: uuid::Uuid = found.try_get("id")?;
            let row = Row::stored(found.try_get("created_by")?, &found.try_get::<String>("visibility")?);
            let digest: String = found.try_get("digest")?;
            files.insert(id, (row, digest));
        }

        // Decide on every file row first, so a denied or missing file never reads image bytes.
        let mut ordered_digests = Vec::with_capacity(ids.len());
        let mut digest_counts = std::collections::HashMap::<String, usize>::with_capacity(ids.len());
        for id in &ids {
            let (file, digest) = files.get(id).ok_or_else(|| laravel::abort(404))?;
            access.row(Action::ReadMedia, *file)?;
            ordered_digests.push(digest.clone());
            *digest_counts.entry(digest.clone()).or_default() += 1;
        }

        let digest_list = digest_counts.keys().cloned().collect::<Vec<_>>().join(",");
        let blob_rows = tx
            .query(
                "SELECT digest,content,mime FROM media_blobs
                 WHERE workspace_id=$1 AND digest=ANY(string_to_array($2,','))",
            )
            .bind(author.workspace)
            .bind(digest_list)
            .select()
            .await?;

        let mut blobs = std::collections::HashMap::with_capacity(blob_rows.len());
        for blob in blob_rows {
            let digest: String = blob.try_get("digest")?;
            let content: Vec<u8> = blob.try_get("content")?;
            let mime: String = blob.try_get("mime")?;
            blobs.insert(digest, (content, mime));
        }

        let mut result = Vec::with_capacity(ordered_digests.len());
        for digest in ordered_digests {
            let remaining = digest_counts.get_mut(&digest).ok_or_else(|| laravel::abort(404))?;
            let blob = if *remaining > 1 {
                *remaining -= 1;
                blobs.get(&digest).ok_or_else(|| laravel::abort(404))?.clone()
            } else {
                blobs.remove(&digest).ok_or_else(|| laravel::abort(404))?
            };
            result.push(blob);
        }
        Ok(result)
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

    #[laravel::test(app = crate::testing::create)]
    async fn contents_loads_a_bounded_batch_in_order_and_enforces_access(app: Application) -> laravel::Result<()> {
        let owner = crate::models::User::factory().create().await?;
        let other = crate::models::User::factory().create().await?;
        app.post("/workspaces")
            .acting_as(&owner)
            .json(json!({"name":"Batch Media"}))
            .await
            .assert_ok();
        let workspace = db::table("workspaces")
            .filter(db::col("name").eq("Batch Media"))
            .value::<uuid::Uuid>("id")
            .await?
            .unwrap();
        let author = Author {
            workspace,
            user: owner.id,
            threads: false,
        };
        let mut expected = Vec::new();
        let mut ids = Vec::new();
        for shade in 0..5u8 {
            let mut cursor = std::io::Cursor::new(Vec::new());
            image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(1, 1, image::Rgb([shade, shade, shade])))
                .write_to(&mut cursor, ImageFormat::Png)
                .unwrap();
            let bytes = cursor.into_inner();
            let id = upload(author, format!("img-{shade}.png"), bytes.clone()).await?;
            ids.push(id);
            expected.push(bytes);
        }

        // Empty slice returns empty without error.
        assert!(contents(author, &[]).await?.is_empty());

        // Preserves exact requested order (reversed).
        let reversed: Vec<_> = ids.iter().copied().rev().collect();
        let loaded = contents(author, &reversed).await?;
        assert_eq!(loaded.len(), 5);
        for (i, (bytes, mime)) in loaded.iter().enumerate() {
            assert_eq!(mime, "image/png");
            assert_eq!(bytes, &expected[4 - i]);
        }

        // Handles duplicate IDs in the same batch.
        let duplicated = contents(author, &[ids[0], ids[2], ids[0]]).await?;
        assert_eq!(duplicated.len(), 3);
        assert_eq!(duplicated[0].0, expected[0]);
        assert_eq!(duplicated[1].0, expected[2]);
        assert_eq!(duplicated[2].0, expected[0]);

        // Rejects batches larger than CONTENT_BATCH_SIZE.
        let mut too_many = ids.clone();
        too_many.push(ids[0]);
        assert!(contents(author, &too_many).await.is_err());

        // Rejects missing file IDs.
        assert!(contents(author, &[ids[0], uuid::Uuid::new_v4()]).await.is_err());

        // Rejects unauthorized user.
        let outsider = Author {
            workspace,
            user: other.id,
            threads: false,
        };
        assert!(contents(outsider, &[ids[0]]).await.is_err());
        Ok(())
    }
}
