use super::publishing::Scope;
use crate::{media, models::User, publishing::application::Author};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response, UploadedFile},
    prelude::*,
    routing::Params,
};
use serde::Deserialize;

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct Upload {
    #[validate(required, max_kilobytes(5120))]
    image: UploadedFile,
}

pub(crate) async fn upload(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Valid(form): Valid<Upload>,
) -> laravel::Result<Response> {
    let id = media::upload(
        scope.author(&user),
        form.image.client_name().to_owned(),
        form.image.bytes().await?,
    )
    .await?;
    Ok(Json(serde_json::json!({"id":id})).into_response())
}

#[derive(Deserialize)]
pub(crate) struct Asset {
    workspace: uuid::Uuid,
    file: uuid::Uuid,
}
impl Asset {
    fn author(&self, user: &User) -> Author {
        Scope {
            workspace: self.workspace,
        }
        .author(user)
    }
}

pub(crate) async fn remove(
    Authenticated(user): Authenticated<User>,
    Params(asset): Params<Asset>,
) -> laravel::Result<Response> {
    media::remove(asset.author(&user), asset.file).await?;
    Ok(Json(serde_json::json!({})).into_response())
}

async fn image(author: Author, id: uuid::Uuid) -> laravel::Result<Response> {
    let (bytes, mime) = media::content(author, id).await?;
    Ok(bytes
        .with_header("content-type", mime)
        .with_header("cache-control", "private, no-store")
        .with_header("x-content-type-options", "nosniff")
        .with_header("referrer-policy", "no-referrer"))
}

pub(crate) async fn show(
    Authenticated(user): Authenticated<User>,
    Params(asset): Params<Asset>,
) -> laravel::Result<Response> {
    image(asset.author(&user), asset.file).await
}

#[derive(Deserialize)]
pub(crate) struct Grant {
    grant: String,
}
pub(crate) async fn fetch(Params(params): Params<Grant>) -> laravel::Result<Response> {
    let (author, id) = media::open_grant(&params.grant)?;
    image(author, id).await
}
