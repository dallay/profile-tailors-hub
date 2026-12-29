use super::publishing::Scope;
use crate::{media, models::User, publishing::application::Author};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response, UploadedFile},
    prelude::*,
    routing::Params,
};
use serde::Deserialize;

#[laravel::query]
pub(crate) struct ListQuery {
    after: Option<String>,
    selected: Option<String>,
}

fn file_id(value: Option<String>) -> laravel::Result<Option<uuid::Uuid>> {
    value
        .map(|value| {
            let id = uuid::Uuid::parse_str(&value).map_err(|_| laravel::abort(422))?;
            if id.get_version_num() == 7 {
                Ok(id)
            } else {
                Err(laravel::abort(422))
            }
        })
        .transpose()
}

pub(crate) async fn index(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Query(query): Query<ListQuery>,
) -> laravel::Result<Response> {
    let page = media::list(scope.author(&user), file_id(query.after)?, file_id(query.selected)?).await?;
    Ok(Json(page)
        .into_response()
        .with_header("cache-control", "private, no-store"))
}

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
    let stored = media::store(
        scope.author(&user),
        form.image.client_name().to_owned(),
        form.image.bytes().await?,
        None,
    )
    .await?;
    Ok(Json(stored).into_response())
}

#[derive(Deserialize)]
pub(crate) struct Asset {
    workspace: uuid::Uuid,
    pub(super) file: uuid::Uuid,
}
impl Asset {
    pub(super) fn author(&self, user: &User) -> Author {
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
