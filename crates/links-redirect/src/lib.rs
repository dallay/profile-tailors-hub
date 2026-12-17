use laravel::{db, foundation::ApplicationBuilder, prelude::*};
pub fn configure_redirects() -> ApplicationBuilder {
    laravel::Application::configure().with_routing(|routes, _| {
        routes
            .web(|route| {
                route.get("/{slug}", redirect);
                route.fallback(async || laravel::abort(404));
            })
            .health("/up");
    })
}

#[derive(serde::Deserialize)]
struct Slug {
    slug: String,
}

async fn redirect(
    laravel::routing::Params(params): laravel::routing::Params<Slug>,
) -> laravel::Result<laravel::http::Response> {
    use laravel::http::IntoResponse;
    let destination: String = db::transaction(async move |tx| {
        tx.query(
            "UPDATE short_links SET clicks=clicks+1 WHERE slug=$1 AND NOT archived
            AND (expires_at IS NULL OR expires_at>$2) AND EXISTS
            (SELECT 1 FROM workspaces WHERE id=workspace_id AND archived_at IS NULL)
            RETURNING destination",
        )
        .bind(params.slug)
        .bind(laravel::now().timestamp().as_second())
        .scalar()
        .await?
        .ok_or_else(|| laravel::abort(404))
    })
    .await?;
    Ok(Redirect::to(destination)
        .with_status(302)
        .with_header("cache-control", "no-store")
        .into_response())
}
