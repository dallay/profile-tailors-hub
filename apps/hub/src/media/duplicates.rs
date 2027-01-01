//! Duplicate files: the same author's files with the same visibility and the exact same bytes.
//! Uploads reuse an existing file now, but older uploads, and any other path that slips one in,
//! can leave several. The author sees them together and keeps one; the others' uses move to it.
use super::row;
use crate::publishing::{
    access::{self, Action},
    application::Author,
};
use laravel::db::{self, FromRow, col, values};
use serde::Serialize;

/// One file of a duplicate group, with what keeping or dropping it affects.
#[derive(Serialize, FromRow)]
pub(crate) struct Copy {
    id: uuid::Uuid,
    name: String,
    /// Posts that show this file.
    posts: i64,
    provider: Option<String>,
    credit_name: Option<String>,
}

/// The most copies a listing shows. A merge still takes the whole group.
const LISTED: i64 = 100;

/// The removed copies, bound as `$1`.
macro_rules! ids {
    () => {
        "string_to_array($1,',')::uuid[]"
    };
}

/// The ids of `file`'s group, `file` included, oldest first. Locked, so a merge sees every copy.
async fn group(
    tx: &mut db::Transaction<'_>,
    workspace: uuid::Uuid,
    file: uuid::Uuid,
) -> laravel::Result<Vec<uuid::Uuid>> {
    let ids = tx
        .query(
            "SELECT d.id FROM media_files f JOIN media_files d
                ON d.workspace_id=f.workspace_id AND d.digest=f.digest
                AND d.created_by=f.created_by AND d.visibility=f.visibility
             WHERE f.workspace_id=$1 AND f.id=$2 ORDER BY d.id FOR UPDATE OF d",
        )
        .bind(workspace)
        .bind(file)
        .select()
        .await?
        .into_iter()
        .map(|row| row.try_get("id"))
        .collect::<Result<_, _>>()?;
    Ok(ids)
}

fn list(ids: &[uuid::Uuid]) -> String {
    ids.iter().map(uuid::Uuid::to_string).collect::<Vec<_>>().join(",")
}

/// The copies of `file` the reader may see, oldest first. A file without copies lists only itself.
pub(crate) async fn index(author: Author, file: uuid::Uuid) -> laravel::Result<Vec<Copy>> {
    db::transaction(async move |tx| {
        let access = access::authorize_read(tx, author).await?;
        let (found, _) = row(tx, author.workspace, file).await?;
        access.row(Action::ReadMedia, found)?;
        // A read: no lock, and at most `LISTED` copies, however many an author left behind. The
        // requested file always takes one of them, so it can still be the one kept.
        let mut copies = tx
            .query(
                "SELECT d.id,d.name,d.provider,d.credit_name,
                (SELECT count(*) FROM post_media m WHERE m.media_id=d.id)
                  + (SELECT count(*) FROM post_thread_item_media m WHERE m.media_id=d.id)
                  + (SELECT count(*) FROM idea_media m WHERE m.media_id=d.id) AS posts
             FROM media_files f JOIN media_files d
                ON d.workspace_id=f.workspace_id AND d.digest=f.digest
                AND d.created_by=f.created_by AND d.visibility=f.visibility
             WHERE f.workspace_id=$1 AND f.id=$2 ORDER BY d.id=f.id DESC, d.id LIMIT $3",
            )
            .bind(author.workspace)
            .bind(file)
            .bind(LISTED)
            .select_as::<Copy>()
            .await?;
        copies.sort_by_key(|copy| copy.id);
        Ok(copies)
    })
    .await
}

/// Keeps `keep` and removes the rest of its group, moving every use of a removed copy to it.
/// Returns how many copies were removed.
pub(crate) async fn merge(author: Author, keep: uuid::Uuid) -> laravel::Result<usize> {
    db::transaction(async move |tx| {
        // The workspace write lock serializes this with uploads, edits and the worker's claims.
        let access = access::authorize(tx, author, Action::DeleteMedia).await?;
        let (kept, _) = row(tx, author.workspace, keep).await?;
        access.row(Action::DeleteMedia, kept)?;
        let others: Vec<_> = group(tx, author.workspace, keep)
            .await?
            .into_iter()
            .filter(|id| *id != keep)
            .collect();
        if others.is_empty() {
            return Ok(0);
        }
        let others_list = list(&others);
        // A post being sent reads its images by id while the provider request runs.
        let sending = tx
            .query(
                "SELECT EXISTS(SELECT FROM publications d JOIN posts p ON p.id=d.post_id
                 WHERE d.state='publishing' AND (p.media_id=ANY(string_to_array($1,',')::uuid[])
                    OR EXISTS(SELECT FROM post_media m WHERE m.post_id=p.id
                        AND m.media_id=ANY(string_to_array($1,',')::uuid[]))
                    OR EXISTS(SELECT FROM post_thread_item_media m
                        WHERE m.post_id=p.id
                        AND m.media_id=ANY(string_to_array($1,',')::uuid[]))))",
            )
            .bind(&others_list)
            .scalar::<bool>()
            .await?;
        if sending == Some(true) {
            return Err(laravel::abort(409));
        }
        let before_thread_repoint: [&'static str; 6] = [
            // Someone editing one of these posts holds the old ids; a new revision makes their
            // save a conflict to reload instead of a missing image.
            concat!("UPDATE posts SET revision=revision+1 WHERE workspace_id=$2 AND $3::uuid IS NOT NULL AND (media_id=ANY(", ids!(), ")
                    OR id IN (SELECT post_id FROM post_media WHERE media_id=ANY(", ids!(), "))
                    OR id IN (SELECT post_id FROM post_thread_item_media WHERE media_id=ANY(", ids!(), ")))"),
            // A post that shows the kept file and a copy keeps only the kept one.
            concat!("DELETE FROM post_media m WHERE m.workspace_id=$2 AND m.media_id=ANY(", ids!(), ")
                    AND EXISTS(SELECT FROM post_media k WHERE k.post_id=m.post_id AND k.media_id=$3)"),
            // Two copies in one post become one, at the first one's position.
            concat!("DELETE FROM post_media m WHERE m.workspace_id=$2 AND m.media_id=ANY(", ids!(), ")
                    AND EXISTS(SELECT FROM post_media e WHERE e.post_id=m.post_id
                        AND e.media_id=ANY(", ids!(), ") AND e.position<m.position AND $3::uuid IS NOT NULL)"),
            concat!("UPDATE post_media SET media_id=$3 WHERE workspace_id=$2 AND media_id=ANY(", ids!(), ")"),
            // Thread item images merge the same way as post_media.
            concat!("DELETE FROM post_thread_item_media m WHERE m.workspace_id=$2 AND m.media_id=ANY(", ids!(), ")
                    AND EXISTS(SELECT FROM post_thread_item_media k WHERE k.post_id=m.post_id AND k.item_position=m.item_position AND k.media_id=$3)"),
            concat!("DELETE FROM post_thread_item_media m WHERE m.workspace_id=$2 AND m.media_id=ANY(", ids!(), ")
                    AND EXISTS(SELECT FROM post_thread_item_media e WHERE e.post_id=m.post_id AND e.item_position=m.item_position
                        AND e.media_id=ANY(", ids!(), ") AND e.position<m.position AND $3::uuid IS NOT NULL)"),
        ];
        for statement in before_thread_repoint {
            tx.query(statement)
                .bind(&others_list)
                .bind(author.workspace)
                .bind(keep)
                .statement()
                .await?;
        }
        db::table("post_thread_item_media")
            .filter(col("workspace_id").eq(author.workspace) & col("media_id").is_in(&others))
            .update(values! { media_id: keep })
            .await?;
        let after_thread_repoint: [&'static str; 7] = [
            concat!("UPDATE posts SET media_id=$3 WHERE workspace_id=$2 AND media_id=ANY(", ids!(), ")"),
            // Ideas keep their images the same way, so deleting a copy never empties one.
            concat!("UPDATE ideas SET revision=revision+1 WHERE workspace_id=$2 AND $3::uuid IS NOT NULL
                    AND id IN (SELECT idea_id FROM idea_media WHERE media_id=ANY(", ids!(), "))"),
            concat!("DELETE FROM idea_media m WHERE m.workspace_id=$2 AND m.media_id=ANY(", ids!(), ")
                    AND EXISTS(SELECT FROM idea_media k WHERE k.idea_id=m.idea_id AND k.media_id=$3)"),
            concat!("DELETE FROM idea_media m WHERE m.workspace_id=$2 AND m.media_id=ANY(", ids!(), ")
                    AND EXISTS(SELECT FROM idea_media e WHERE e.idea_id=m.idea_id
                        AND e.media_id=ANY(", ids!(), ") AND e.position<m.position AND $3::uuid IS NOT NULL)"),
            concat!("UPDATE idea_media SET media_id=$3 WHERE workspace_id=$2 AND media_id=ANY(", ids!(), ")"),
            // The provider requires its credit wherever the photo appears.
            concat!("UPDATE media_files k SET provider=o.provider,provider_id=o.provider_id,
                    credit_name=o.credit_name,credit_url=o.credit_url
                 FROM (SELECT provider,provider_id,credit_name,credit_url FROM media_files
                       WHERE workspace_id=$2 AND id=ANY(", ids!(), ") AND provider IS NOT NULL ORDER BY id LIMIT 1) o
                 WHERE k.id=$3 AND k.provider IS NULL"),
            concat!("DELETE FROM media_files WHERE workspace_id=$2 AND id=ANY(", ids!(), ") AND $3::uuid IS NOT NULL"),
        ];
        for statement in after_thread_repoint {
            tx.query(statement)
                .bind(&others_list)
                .bind(author.workspace)
                .bind(keep)
                .statement()
                .await?;
        }
        Ok(others.len())
    })
    .await
}
