use super::media::Asset;
use crate::{media::duplicates, models::User};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    routing::Params,
};

/// Keeps the file and merges its exact copies into it.
pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(asset): Params<Asset>,
) -> laravel::Result<Response> {
    let removed = duplicates::merge(asset.author(&user), asset.file).await?;
    Ok(Json(serde_json::json!({ "removed": removed })).into_response())
}
