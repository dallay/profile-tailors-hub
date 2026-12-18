use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{auth, feedback, links, media, newsletters, platform, publishing, welcome, workspaces};

pub mod urls {
    use crate::http::handlers::{newsletters, platform, workspaces};
    use laravel::prelude::*;

    pub fn create_workspace() -> laravel::Result<String> {
        route!(workspaces::create)
    }

    pub fn platform() -> laravel::Result<String> {
        route!(platform::index)
    }

    pub fn newsletter_index(workspace: u64) -> laravel::Result<String> {
        route!(newsletters::index, workspace)
    }

    pub fn newsletter_subscribers(workspace: u64) -> laravel::Result<String> {
        route!(newsletters::subscribe, workspace)
    }

    pub fn newsletter_campaign_update(workspace: u64, id: u64) -> laravel::Result<String> {
        route!(newsletters::update, workspace, id)
    }

    pub fn newsletter_subscriber_unsubscribe(workspace: u64, id: u64) -> laravel::Result<String> {
        route!(newsletters::suppress, workspace, id)
    }

    pub fn newsletter_campaigns(workspace: u64) -> laravel::Result<String> {
        route!(newsletters::create, workspace)
    }

    pub fn newsletter_campaign_send(workspace: u64, id: u64) -> laravel::Result<String> {
        route!(newsletters::send, workspace, id)
    }

    pub fn newsletter_subscribe(workspace: u64) -> laravel::Result<String> {
        route!(newsletters::public_subscribe, workspace)
    }

    pub fn newsletter_subscribe_form(workspace: u64) -> laravel::Result<String> {
        route!(newsletters::subscribe_form, workspace)
    }

    pub fn newsletter_confirm(token: &str) -> laravel::Result<String> {
        route!(newsletters::confirm, token)
    }

    pub fn newsletter_confirm_form(token: &str) -> laravel::Result<String> {
        route!(newsletters::confirm_form, token)
    }

    pub fn newsletter_unsubscribe(token: &str) -> laravel::Result<String> {
        route!(newsletters::unsubscribe, token)
    }

    pub fn newsletter_unsubscribe_form(token: &str) -> laravel::Result<String> {
        route!(newsletters::unsubscribe_form, token)
    }
}

pub fn routes(route: &mut Router) {
    route.get("/newsletters/subscribe/{workspace}", newsletters::subscribe_form);
    route
        .post("/newsletters/subscribe/{workspace}", newsletters::public_subscribe)
        .middleware(Throttle::per_minute(5).bucket("newsletter-signup"));
    route.get("/newsletters/confirm/{token}", newsletters::confirm_form);
    route
        .post("/newsletters/confirm/{token}", newsletters::confirm)
        .middleware(Throttle::per_minute(20).bucket("newsletter-confirm"));
    route.get("/newsletters/unsubscribe/{token}", newsletters::unsubscribe_form);
    route
        .post("/newsletters/unsubscribe/{token}", newsletters::unsubscribe)
        .middleware(Throttle::per_minute(20).bucket("newsletter-unsubscribe"));
    route.get("/register", auth::show_register);
    route.get("/delivery/images/{grant}", media::fetch);
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route
            .post("/login", auth::login)
            .middleware(Throttle::per_minute(5).bucket("login"));
        route
            .post("/register", auth::register)
            .middleware(Throttle::per_minute(4).bucket("register"));
        route.get("/forgot-password", auth::show_forgot);
        route
            .post("/forgot-password", auth::forgot)
            .middleware(Throttle::per_minute(4).bucket("forgot-password"));
        route.get("/reset-password/{token}", auth::show_reset);
        route
            .post("/reset-password", auth::reset)
            .middleware(Throttle::per_minute(5).bucket("reset-password"));
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/oauth/{provider}/callback", publishing::callback);
        route.get("/verify-email", auth::verification_notice);
        route
            .get("/verify-email/{id}/{hash}", auth::verify_email)
            .middleware(Throttle::per_minute(10).bucket("verify-email"));
        route
            .post("/email/verification-notification", auth::resend)
            .middleware(Throttle::per_minute(2).bucket("resend-verification"));
        route.post("/logout", auth::logout);

        route.middleware(RequireVerifiedEmail).group(|route| {
            route.get("/", welcome::show);
            route.get("/platform", platform::index);
            route.post("/platform/waitlist/{id}", platform::update);
            route.get("/w/{workspace}/links", links::index);
            route
                .post("/w/{workspace}/links", links::store)
                .middleware(Throttle::per_minute(30).bucket("links"));
            route
                .post("/w/{workspace}/links/{link}", links::update)
                .middleware(Throttle::per_minute(30).bucket("links"));
            route.get("/w/{workspace}/feedback", feedback::index);
            route.get("/w/{workspace}/newsletters", newsletters::index);
            route
                .post("/w/{workspace}/newsletters/subscribers", newsletters::subscribe)
                .middleware(Throttle::per_minute(30).bucket("newsletter-subscribers"));
            route.post(
                "/w/{workspace}/newsletters/subscribers/{id}/unsubscribe",
                newsletters::suppress,
            );
            route.post("/w/{workspace}/newsletters/campaigns", newsletters::create);
            route.post("/w/{workspace}/newsletters/campaigns/{id}", newsletters::update);
            route.post("/w/{workspace}/newsletters/campaigns/{id}/send", newsletters::send);
            route.get("/w/{workspace}/publishing", publishing::index);
            route.post("/w/{workspace}/publishing/posts", publishing::edit);
            route.post("/w/{workspace}/publishing/connect", publishing::connect);
            route.post("/w/{workspace}/publishing/disconnect", publishing::disconnect);
            route.post("/w/{workspace}/media", media::upload);
            route.get("/w/{workspace}/media/{file}", media::show);
            route.post("/w/{workspace}/media/{file}/delete", media::remove);
            route.get("/workspaces", workspaces::index);
            route.get("/workspaces/archived", workspaces::archived);
            route
                .post("/workspaces", workspaces::create)
                .middleware(Throttle::per_minute(5).bucket("create-workspace"));
            route
                .post("/workspaces/invitations/accept", workspaces::accept)
                .middleware(Throttle::per_minute(6).bucket("accept-invitation"));
            route.get("/workspaces/{workspace}", workspaces::settings);
            route
                .post("/workspaces/{workspace}/select", workspaces::select)
                .middleware(Throttle::per_minute(30).bucket("select-workspace"));
            route
                .post("/workspaces/{workspace}/actions", workspaces::update)
                .middleware(Throttle::per_minute(10).bucket("workspace-action"));
            route
                .post("/workspaces/{workspace}/invitations", workspaces::issue)
                .middleware(Throttle::per_minute(5).bucket("issue-invitation"));
        });
    });

    route.fallback(async || laravel::abort(404));
}
