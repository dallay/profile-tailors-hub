use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::features::{self, Feature};

/// Answers a workspace route like a missing one while its feature is off for that workspace.
#[middleware]
pub async fn require_feature(request: Request, next: Next, feature: Feature) -> laravel::Result<Response> {
    let workspace = request
        .route("workspace")
        .and_then(|id| id.parse::<uuid::Uuid>().ok())
        .ok_or_else(|| laravel::abort(404))?;
    if !features::enabled(Some(workspace)).await?.has(feature) {
        return Err(laravel::abort(404));
    }
    Ok(next.run(request).await)
}
