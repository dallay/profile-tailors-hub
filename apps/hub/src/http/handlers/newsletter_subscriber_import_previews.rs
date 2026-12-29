use crate::{models::User, newsletters};
use laravel::{
    auth::Authenticated,
    http::{IntoResponse, Json, Response, UploadedFile},
    prelude::*,
    routing::Params,
};

use super::newsletters::Scope;

#[laravel::query]
#[derive(Default)]
pub(crate) struct PreviewQuery {
    #[serde(rename = "publicationId")]
    publication_id: Option<uuid::Uuid>,
    email_column: Option<String>,
    status_column: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub(crate) struct PreviewUpload {
    #[validate(required, max_kilobytes(2048))]
    file: UploadedFile,
    email_column: Option<String>,
    status_column: Option<String>,
}

pub(crate) async fn store(
    Authenticated(user): Authenticated<User>,
    Params(scope): Params<Scope>,
    Query(query): Query<PreviewQuery>,
    Valid(form): Valid<PreviewUpload>,
) -> laravel::Result<Response> {
    let file_name = form.file.client_name().to_owned();
    let bytes = form.file.bytes().await?;
    let email_column = form.email_column.or(query.email_column);
    let status_column = form.status_column.or(query.status_column);
    let preview = newsletters::imports::preview(
        scope.workspace,
        user.id,
        query.publication_id,
        file_name,
        bytes,
        email_column,
        status_column,
    )
    .await?;
    Ok(Json(preview)
        .into_response()
        .with_header("cache-control", "private, no-store"))
}
