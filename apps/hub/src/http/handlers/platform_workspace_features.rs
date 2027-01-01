use super::platform_features::Change;
use crate::{
    features::{self, Feature},
    models::User,
};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response},
    prelude::*,
    routing::Params,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Target {
    workspace: uuid::Uuid,
    feature: String,
}

pub(crate) async fn update(
    Authenticated(user): Authenticated<User>,
    Params(target): Params<Target>,
    Valid(change): Valid<Change>,
) -> laravel::Result<Response> {
    let feature = Feature::parse(&target.feature).or_abort(404)?;
    features::set(user.id, feature, Some(target.workspace), change.state).await?;
    Ok(Json(serde_json::json!({})).into_response())
}
