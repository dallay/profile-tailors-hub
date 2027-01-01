use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Clone, Section)]
pub struct Links {
    #[env("LINKS_PUBLIC_URL")]
    pub public_url: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Publishing {
    #[env("PUBLISHING_DRIVER")]
    pub driver: Option<String>,
    #[env("LINKEDIN_CLIENT_ID")]
    pub client_id: Option<String>,
    #[env("LINKEDIN_CLIENT_SECRET")]
    pub secret: Option<String>,
    #[env("LINKEDIN_WIREMOCK_CLIENT_ID")]
    pub wiremock_client_id: Option<String>,
    #[env("LINKEDIN_WIREMOCK_CLIENT_SECRET")]
    pub wiremock_secret: Option<String>,
    #[env("LINKEDIN_REDIRECT_URI")]
    pub redirect: Option<String>,
    #[env("LINKEDIN_BASE_URL")]
    pub api_base_url: Option<String>,
    #[env("LINKEDIN_TOKEN_BASE_URL")]
    pub token_base_url: Option<String>,
    #[env("LINKEDIN_AUTHORIZATION_BASE_URL")]
    pub authorization_base_url: Option<String>,
    #[env("LINKEDIN_API_VERSION")]
    pub api_version: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Threads {
    #[env("THREADS_DRIVER")]
    pub driver: Option<String>,
    #[env("THREADS_CLIENT_ID")]
    pub client_id: Option<String>,
    #[env("THREADS_CLIENT_SECRET")]
    pub secret: Option<String>,
    #[env("THREADS_WIREMOCK_CLIENT_ID")]
    pub wiremock_client_id: Option<String>,
    #[env("THREADS_WIREMOCK_CLIENT_SECRET")]
    pub wiremock_secret: Option<String>,
    #[env("THREADS_REDIRECT_URI")]
    pub redirect: Option<String>,
    #[env("THREADS_API_BASE_URL")]
    pub api_base_url: Option<String>,
    #[env("THREADS_AUTHORIZATION_BASE_URL")]
    pub authorization_base_url: Option<String>,
}

#[derive(Clone, Section)]
pub struct Margindrop {
    #[env("MARGINDROP_APP_URL")]
    pub app_url: Option<String>,
}

#[derive(Clone, Section)]
pub struct ResendWebhook {
    #[env("RESEND_WEBHOOK_SECRET")]
    pub secret: Option<String>,
}

#[derive(Clone, Section)]
pub struct ResendReconciliation {
    #[env("RESEND_API_KEY")]
    pub key: Option<String>,
    #[env("RESEND_API_BASE_URL")]
    pub api_base_url: Option<String>,
    #[env("MAIL_MAILER")]
    pub mailer: Option<String>,
}

#[derive(Clone, Section)]
pub struct TestDatabaseUrls {
    #[env("DATABASE_URL")]
    pub database_url: Option<String>,
    #[env("DB_WRITE_URL")]
    pub write_url: Option<String>,
}

#[derive(Clone, Section)]
pub struct Metrics {
    #[env("METRICS_BEARER_TOKEN")]
    pub token: Option<String>,
}

/// Disable newsletter provider traffic independently of account verification and recovery mail.
#[derive(Clone, Section)]
pub struct NewsletterDelivery {
    #[env("NEWSLETTER_DELIVERY_ENABLED", default = true)]
    pub enabled: bool,
}

/// Stop advertising new RFC 8058 links without disabling the endpoint or old links.
#[derive(Clone, Section)]
pub struct NewsletterOneClick {
    #[env("NEWSLETTER_ONE_CLICK_ENABLED", default = true)]
    pub enabled: bool,
}

#[derive(Clone, Section)]
pub struct Unsplash {
    #[env("UNSPLASH_ACCESS_KEY")]
    pub access_key: Option<String>,
    #[env("UNSPLASH_API_BASE_URL")]
    pub api_base_url: Option<String>,
}

/// Feeds are fetched from public addresses only. Tests and local runs serve fixtures on this one
/// address; production ignores it.
#[derive(Clone, Section)]
pub struct IdeaFeeds {
    #[env("IDEA_FEEDS_TRUSTED_HOST")]
    pub trusted_host: Option<String>,
}
