use laravel::{foundation::ApplicationBuilder, prelude::*};
pub fn configure_redirects() -> ApplicationBuilder {
    laravel::Application::configure().with_routing(|routes, _| {
        routes
            .web(|route| {
                route
                    .get("/{slug}", redirect)
                    .middleware(laravel::http::middleware::Throttle::per_minute(60).bucket("redirect"));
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
    let destination = links_core::application::resolve(
        &links_core::infrastructure::PostgresLinkStore,
        &params.slug,
        laravel::now().timestamp().as_second(),
    )
    .await?
    .ok_or_else(|| laravel::abort(404))?;
    Ok(Redirect::to(destination)
        .with_status(302)
        .with_header("cache-control", "no-store")
        .into_response())
}
