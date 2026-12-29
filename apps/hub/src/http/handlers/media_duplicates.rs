use super::media::Asset;
use crate::{media::duplicates, models::User};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    routing::Params,
};

/// The exact copies of a library file, so its author can choose which one to keep.
pub(crate) async fn index(
    Authenticated(user): Authenticated<User>,
    Params(asset): Params<Asset>,
) -> laravel::Result<Response> {
    let copies = duplicates::index(asset.author(&user), asset.file).await?;
    Ok(Json(serde_json::json!({ "copies": copies }))
        .into_response()
        .with_header("cache-control", "private, no-store"))
}
