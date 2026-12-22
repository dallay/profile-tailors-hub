use crate::newsletters;
use laravel::{
    http::{IntoResponse, Response},
    inertia::{self, props},
    routing::Params,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct Scope {
    id: uuid::Uuid,
}

pub(crate) async fn index(Params(scope): Params<Scope>) -> laravel::Result<Response> {
    let Some((publication, issues, recommendations)) = newsletters::publications::archive(scope.id).await? else {
        return Err(laravel::abort(404));
    };
    Ok(inertia::render(
        "NewsletterArchive",
        props! {publication=>publication,issues=>issues,recommendations=>recommendations},
    )
    .into_response())
}
