//! Response headers that tell the browser how strictly it may run the application.
use laravel::http::{Next, Request, Response, middleware};

/// The origins the Vite development server serves from, when one is running.
fn development_origins() -> Option<(String, String)> {
    let url = std::fs::read_to_string(laravel::config().app.public_path("hot")).ok()?;
    let url = url.trim();
    let (scheme, rest) = url.split_once("://")?;
    let authority = rest.split('/').next()?;
    Some((format!("{scheme}://{authority}"), format!("ws://{authority}")))
}

/// The content security policy for a request, which names the nonce that the page's scripts
/// carry.
///
/// Images may come from any `https://` origin: members' pictures are served from each social
/// network's own media hosts.
fn content_security_policy(nonce: &str) -> String {
    let mut connect = String::from("'self'");
    let mut font = String::from("'self' data: https://fonts.bunny.net");
    let mut style = String::from("'self' 'unsafe-inline' https://fonts.bunny.net");
    if laravel::config().app.debug
        && let Some((origin, socket)) = development_origins()
    {
        connect.push_str(&format!(" {origin} {socket}"));
        // In development the stylesheets, and the fonts they reference, come from Vite.
        font.push_str(&format!(" {origin}"));
        style.push_str(&format!(" {origin}"));
    }
    format!(
        "default-src 'self'; base-uri 'self'; object-src 'none'; frame-ancestors 'none'; \
         form-action 'self'; script-src 'self' 'nonce-{nonce}' 'strict-dynamic'; \
         style-src {style}; img-src 'self' data: blob: https:; \
         font-src {font}; connect-src {connect}"
    )
}

/// Sets a header unless the response already carries one, so a handler that asks for a
/// stricter value keeps it.
fn with_default_header(response: Response, name: &str, value: &str) -> Response {
    if response.headers().contains_key(name) {
        return response;
    }
    response.with_header(name, value)
}

#[middleware]
pub async fn security_headers(request: Request, next: Next) -> Response {
    let secure = request.is_secure() || laravel::config().app.url.starts_with("https://");
    let nonce = laravel::str::random(32);
    laravel::view::use_csp_nonce(&nonce);

    let response = next.run(request).await;
    let response = with_default_header(response, "content-security-policy", &content_security_policy(&nonce));
    let response = with_default_header(response, "x-frame-options", "DENY");
    let response = with_default_header(response, "referrer-policy", "strict-origin-when-cross-origin");
    let response = with_default_header(response, "x-content-type-options", "nosniff");
    let response = with_default_header(
        response,
        "permissions-policy",
        "camera=(), geolocation=(), microphone=()",
    );

    if secure {
        return with_default_header(
            response,
            "strict-transport-security",
            "max-age=31536000; includeSubDomains",
        );
    }
    response
}
