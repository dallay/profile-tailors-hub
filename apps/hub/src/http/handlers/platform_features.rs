use crate::{
    features::{self, Feature, Switch},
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
    feature: String,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct Change {
    pub(super) state: Switch,
}

pub(crate) async fn update(
    Authenticated(user): Authenticated<User>,
    Params(target): Params<Target>,
    Valid(change): Valid<Change>,
) -> laravel::Result<Response> {
    let feature = Feature::parse(&target.feature).or_abort(404)?;
    features::set(user.id, feature, None, change.state).await?;
    Ok(Json(serde_json::json!({})).into_response())
}
