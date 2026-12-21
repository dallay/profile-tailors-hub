use laravel::{foundation::ApplicationBuilder, prelude::*};

pub mod config;
use config::services::LinksPublic;
pub fn configure_redirects() -> ApplicationBuilder {
    laravel::Application::configure()
        .with_config(|config, env| {
            config.discover(env!("CARGO_CRATE_NAME"), env);
        })
        .with_routing(|routes, _| {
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
    request: laravel::http::Request,
) -> laravel::Result<laravel::http::Response> {
    use laravel::http::IntoResponse;
    let public_url = laravel::config().section::<LinksPublic>().public_url.clone();
    let default_host = public_url.as_deref().and_then(links_core::application::host_from_url);
    let host = request
        .header("host")
        .as_deref()
        .and_then(links_core::application::normalize_host);
    let now = laravel::now().timestamp().as_second();
    let destination = match (default_host, host) {
        (None, _) => {
            links_core::application::resolve(&links_core::infrastructure::PostgresLinkStore, &params.slug, now).await?
        }
        (Some(canonical), Some(host)) if host == canonical => {
            links_core::application::resolve(&links_core::infrastructure::PostgresLinkStore, &params.slug, now).await?
        }
        (Some(_), Some(host)) => {
            links_core::application::resolve_for_host(
                &links_core::infrastructure::PostgresLinkStore,
                &host,
                &params.slug,
                now,
            )
            .await?
        }
        _ => None,
    }
    .ok_or_else(|| laravel::abort(404))?;
    Ok(Redirect::to(destination)
        .with_status(302)
        .with_header("cache-control", "no-store")
        .into_response())
}
