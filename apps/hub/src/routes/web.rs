use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::features::Feature;
use crate::http::handlers::{
    auth, feedback, idea_feed_item_images, idea_feed_refreshes, idea_feeds, idea_groups, idea_placements, idea_tags,
    idea_templates, ideas, link_collections, link_domain_verifications, link_domains, link_preferences, links, media,
    media_duplicates, media_merges, newsletter_archive, newsletter_campaign_content, newsletter_campaign_reviews,
    newsletter_campaigns, newsletter_domain_verifications, newsletter_domains, newsletter_publication_appearance,
    newsletter_publications, newsletter_recommendations, newsletter_resend_accounts, newsletter_segments,
    newsletter_senders, newsletter_sequence_statuses, newsletter_sequences, newsletter_subscriber_import_errors,
    newsletter_subscriber_import_previews, newsletter_subscriber_imports, newsletter_templates, newsletters, platform,
    platform_features, platform_workspace_features, publishing, publishing_account_profiles,
    publishing_account_share_requests, publishing_account_shares, publishing_accounts, publishing_schedule,
    publishing_transfer_undos, publishing_transfers, social_logins, unsplash_photos, welcome, workspaces,
};
use crate::http::middleware::{account_link_origin, require_feature, throttle_unsubscribe};

pub mod urls {
    use crate::http::handlers::{newsletter_campaigns, newsletters, platform, workspaces};
    use laravel::prelude::*;

    pub fn create_workspace() -> laravel::Result<String> {
        route!(workspaces::create)
    }

    pub fn platform() -> laravel::Result<String> {
        route!(platform::index)
    }

    pub fn newsletter_index(workspace: uuid::Uuid) -> laravel::Result<String> {
        route!(newsletters::index, workspace)
    }

    pub fn newsletter_subscribers(workspace: uuid::Uuid) -> laravel::Result<String> {
        route!(newsletters::subscribe, workspace)
    }

    pub fn newsletter_campaign(workspace: uuid::Uuid, id: uuid::Uuid) -> laravel::Result<String> {
        route!(newsletter_campaigns::show, workspace, id)
    }

    pub fn newsletter_campaign_update(workspace: uuid::Uuid, id: uuid::Uuid) -> laravel::Result<String> {
        route!(newsletters::update, workspace, id)
    }

    pub fn newsletter_subscriber_unsubscribe(workspace: uuid::Uuid, id: uuid::Uuid) -> laravel::Result<String> {
        route!(newsletters::suppress, workspace, id)
    }

    pub fn newsletter_campaigns(workspace: uuid::Uuid) -> laravel::Result<String> {
        route!(newsletters::create, workspace)
    }

    pub fn newsletter_campaign_send(workspace: uuid::Uuid, id: uuid::Uuid) -> laravel::Result<String> {
        route!(newsletters::send, workspace, id)
    }

    pub fn newsletter_subscribe(workspace: uuid::Uuid) -> laravel::Result<String> {
        route!(newsletters::public_subscribe, workspace)
    }

    pub fn newsletter_subscribe_form(workspace: uuid::Uuid) -> laravel::Result<String> {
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
    route.get("/newsletters/publications/{id}", newsletter_archive::index);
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
        // Mail clients post RFC 8058 one-click requests without a session; the link's sealed
        // token is what authorizes the change.
        .without_middleware::<PreventRequestForgery>()
        .middleware(throttle_unsubscribe);
    route.get("/register", auth::show_register);
    route.get("/delivery/images/{grant}", media::fetch);
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route
            .post("/login", auth::login)
            .middleware(Throttle::per_minute(5).bucket("login"));
        route
            .post("/register", auth::register)
            .middleware(account_link_origin)
            .middleware(Throttle::per_minute(4).bucket("register"));
        route.get("/forgot-password", auth::show_forgot);
        route
            .post("/forgot-password", auth::forgot)
            .middleware(account_link_origin)
            .middleware(Throttle::per_minute(4).bucket("forgot-password"));
        route
            .get("/reset-password/{token}", auth::show_reset)
            .middleware(account_link_origin);
        route
            .post("/reset-password", auth::reset)
            .middleware(account_link_origin)
            .middleware(Throttle::per_minute(5).bucket("reset-password"));
        route
            .get("/auth/{provider}/redirect", social_logins::create)
            .middleware(Throttle::per_minute(10).bucket("social-login"));
        route
            .get("/auth/{provider}/callback", social_logins::store)
            .middleware(Throttle::per_minute(10).bucket("social-login-callback"));
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/oauth/{provider}/callback", publishing::callback);
        route.get("/verify-email", auth::verification_notice);
        route
            .get("/verify-email/{id}/{hash}", auth::verify_email)
            .middleware(account_link_origin)
            .middleware(Throttle::per_minute(10).bucket("verify-email"));
        route
            .post("/email/verification-notification", auth::resend)
            .middleware(account_link_origin)
            .middleware(Throttle::per_minute(2).bucket("resend-verification"));
        route.post("/logout", auth::logout);

        route.middleware(RequireVerifiedEmail).group(|route| {
            route.get("/", welcome::show);
            route.get("/platform", platform::index);
            route.post("/platform/waitlist/{id}", platform::update);
            route.post("/platform/features/{feature}", platform_features::update);
            route.post(
                "/platform/workspaces/{workspace}/features/{feature}",
                platform_workspace_features::update,
            );
            route.middleware(require_feature(Feature::Links)).group(|route| {
                route.get("/w/{workspace}/links", links::index);
                route
                    .post("/w/{workspace}/links", links::store)
                    .middleware(Throttle::per_minute(30).bucket("links"));
                route.post("/w/{workspace}/links/collections", link_collections::store);
                route.post(
                    "/w/{workspace}/links/collections/{collection}/delete",
                    link_collections::destroy,
                );
                route
                    .post("/w/{workspace}/links/domains", link_domains::store)
                    .middleware(Throttle::per_minute(10).bucket("link-domains"));
                route.post(
                    "/w/{workspace}/links/domains/{domain}/verify",
                    link_domain_verifications::store,
                );
                route.post("/w/{workspace}/links/domains/{domain}/delete", link_domains::destroy);
                route.post("/w/{workspace}/links/preferences", link_preferences::store);
                route
                    .post("/w/{workspace}/links/{link}", links::update)
                    .middleware(Throttle::per_minute(30).bucket("links"));
            });
            route.middleware(require_feature(Feature::Ideas)).group(|route| {
                route.get("/w/{workspace}/ideas", ideas::index);
                route.post("/w/{workspace}/ideas", ideas::store);
                route.post("/w/{workspace}/ideas/groups", idea_groups::store);
                route.post("/w/{workspace}/ideas/groups/{group}", idea_groups::update);
                route.post("/w/{workspace}/ideas/groups/{group}/delete", idea_groups::destroy);
                route.post("/w/{workspace}/ideas/tags", idea_tags::store);
                route.post("/w/{workspace}/ideas/tags/{tag}/delete", idea_tags::destroy);
                route.get("/w/{workspace}/ideas/feeds", idea_feeds::index);
                route.post("/w/{workspace}/ideas/feeds", idea_feeds::store);
                route.post("/w/{workspace}/ideas/feeds/refreshes", idea_feed_refreshes::store);
                route.post(
                    "/w/{workspace}/ideas/feeds/items/{item}/image",
                    idea_feed_item_images::store,
                );
                route.post("/w/{workspace}/ideas/feeds/{feed}/delete", idea_feeds::destroy);
                route.get("/w/{workspace}/ideas/templates", idea_templates::index);
                route.post("/w/{workspace}/ideas/templates", idea_templates::store);
                route.post("/w/{workspace}/ideas/templates/{template}", idea_templates::update);
                route.post(
                    "/w/{workspace}/ideas/templates/{template}/delete",
                    idea_templates::destroy,
                );
                route.get("/w/{workspace}/ideas/{idea}", ideas::show);
                route.post("/w/{workspace}/ideas/{idea}", ideas::update);
                route.post("/w/{workspace}/ideas/{idea}/delete", ideas::destroy);
                route.post("/w/{workspace}/ideas/{idea}/placement", idea_placements::store);
            });
            route.middleware(require_feature(Feature::Feedback)).group(|route| {
                route.get("/w/{workspace}/feedback", feedback::index);
            });
            route.middleware(require_feature(Feature::Newsletters)).group(|route| {
                route.get("/w/{workspace}/newsletters", newsletters::index);
                route.post(
                    "/w/{workspace}/newsletters/publications",
                    newsletter_publications::store,
                );
                route.post(
                    "/w/{workspace}/newsletters/publications/{id}/appearance",
                    newsletter_publication_appearance::store,
                );
                route.post(
                    "/w/{workspace}/newsletters/providers/resend",
                    newsletter_resend_accounts::store,
                );
                route.post(
                    "/w/{workspace}/newsletters/providers/resend/delete",
                    newsletter_resend_accounts::destroy,
                );
                route.post("/w/{workspace}/newsletters/domains", newsletter_domains::store);
                route.post(
                    "/w/{workspace}/newsletters/domains/{id}/verify",
                    newsletter_domain_verifications::store,
                );
                route.post(
                    "/w/{workspace}/newsletters/domains/{id}/refresh",
                    newsletter_domain_verifications::update,
                );
                route.post(
                    "/w/{workspace}/newsletters/domains/{id}/delete",
                    newsletter_domains::destroy,
                );
                route.post(
                    "/w/{workspace}/newsletters/publications/{id}/sender",
                    newsletter_senders::store,
                );
                route.post("/w/{workspace}/newsletters/templates", newsletter_templates::store);
                route.get("/w/{workspace}/newsletters/templates/{id}", newsletter_templates::show);
                route.post(
                    "/w/{workspace}/newsletters/templates/{id}/delete",
                    newsletter_templates::destroy,
                );
                route.post(
                    "/w/{workspace}/newsletters/recommendations",
                    newsletter_recommendations::store,
                );
                route.post(
                    "/w/{workspace}/newsletters/recommendations/{id}/delete",
                    newsletter_recommendations::destroy,
                );
                route.post("/w/{workspace}/newsletters/segments", newsletter_segments::store);
                route.post(
                    "/w/{workspace}/newsletters/segments/{id}/delete",
                    newsletter_segments::destroy,
                );
                route.post("/w/{workspace}/newsletters/sequences", newsletter_sequences::store);
                route.post(
                    "/w/{workspace}/newsletters/sequences/{id}/status",
                    newsletter_sequence_statuses::update,
                );
                route
                    .post("/w/{workspace}/newsletters/subscribers", newsletters::subscribe)
                    .middleware(Throttle::per_minute(30).bucket("newsletter-subscribers"));
                route
                    .post(
                        "/w/{workspace}/newsletters/subscriber-imports/preview",
                        newsletter_subscriber_import_previews::store,
                    )
                    .middleware(Throttle::per_minute(10).bucket("newsletter-subscriber-import-preview"));
                route.get(
                    "/w/{workspace}/newsletters/subscriber-imports",
                    newsletter_subscriber_imports::index,
                );
                route
                    .post(
                        "/w/{workspace}/newsletters/subscriber-imports",
                        newsletter_subscriber_imports::store,
                    )
                    .middleware(Throttle::per_minute(5).bucket("newsletter-subscriber-import-commit"));
                route.get(
                    "/w/{workspace}/newsletters/subscriber-imports/{id}",
                    newsletter_subscriber_imports::show,
                );
                route.get(
                    "/w/{workspace}/newsletters/subscriber-imports/{id}/errors",
                    newsletter_subscriber_import_errors::show,
                );
                route.post(
                    "/w/{workspace}/newsletters/subscribers/{id}/unsubscribe",
                    newsletters::suppress,
                );
                route.post("/w/{workspace}/newsletters/campaigns", newsletters::create);
                route.get("/w/{workspace}/newsletters/campaigns/{id}", newsletter_campaigns::show);
                route.get(
                    "/w/{workspace}/newsletters/campaigns/{id}/content",
                    newsletter_campaign_content::show,
                );
                route.get(
                    "/w/{workspace}/newsletters/campaigns/{id}/review",
                    newsletter_campaign_reviews::show,
                );
                route.post("/w/{workspace}/newsletters/campaigns/{id}", newsletters::update);
                route.post("/w/{workspace}/newsletters/campaigns/{id}/send", newsletters::send);
            });
            route.middleware(require_feature(Feature::Social)).group(|route| {
                route.get("/w/{workspace}/publishing", publishing::index);
                route.post("/w/{workspace}/publishing/posts", publishing::edit);
                route
                    .post("/w/{workspace}/publishing/posts/batch", publishing::store)
                    .middleware(Throttle::per_minute(20).bucket("social-post-batch"));
                route.post("/w/{workspace}/publishing/schedule", publishing_schedule::store);
                route.post("/w/{workspace}/publishing/connect", publishing::connect);
                route.post("/w/{workspace}/publishing/disconnect", publishing::disconnect);
                route.post(
                    "/w/{workspace}/publishing/accounts/{account}",
                    publishing_accounts::update,
                );
                route.post(
                    "/w/{workspace}/publishing/accounts/{account}/delete",
                    publishing_accounts::destroy,
                );
                route.post(
                    "/w/{workspace}/publishing/accounts/{account}/shares",
                    publishing_account_shares::store,
                );
                route.post(
                    "/w/{workspace}/publishing/accounts/{account}/shares/delete",
                    publishing_account_shares::destroy,
                );
                route
                    .post(
                        "/w/{workspace}/publishing/accounts/{account}/profile",
                        publishing_account_profiles::store,
                    )
                    .middleware(Throttle::per_minute(30).bucket("social-account-profile"));
                route.get(
                    "/w/{workspace}/publishing/account-shares",
                    publishing_account_share_requests::index,
                );
                route.post(
                    "/w/{workspace}/publishing/account-shares/{request}",
                    publishing_account_share_requests::update,
                );
                route.post(
                    "/w/{workspace}/publishing/account-shares/{request}/delete",
                    publishing_account_share_requests::destroy,
                );
                route.get("/w/{workspace}/publishing/transfers", publishing_transfers::index);
                route.post("/w/{workspace}/publishing/transfers", publishing_transfers::store);
                route.post(
                    "/w/{workspace}/publishing/transfers/{transfer}",
                    publishing_transfers::update,
                );
                route.post(
                    "/w/{workspace}/publishing/transfers/{transfer}/undo",
                    publishing_transfer_undos::store,
                );
            });
            // Ideas and Social both attach media, so these stay on with either one off.
            route.get("/w/{workspace}/media", media::index);
            route.post("/w/{workspace}/media", media::upload);
            route.get("/w/{workspace}/media/{file}", media::show);
            route.post("/w/{workspace}/media/{file}/delete", media::remove);
            route
                .get("/w/{workspace}/media/{file}/duplicates", media_duplicates::index)
                .middleware(Throttle::per_minute(60).bucket("media-duplicates"));
            route
                .post("/w/{workspace}/media/{file}/merge", media_merges::store)
                .middleware(Throttle::per_minute(20).bucket("media-merge"));
            route
                .get("/w/{workspace}/unsplash-photos", unsplash_photos::index)
                .middleware(Throttle::per_minute(30).bucket("unsplash-search"));
            route
                .post("/w/{workspace}/unsplash-photos", unsplash_photos::store)
                .middleware(Throttle::per_minute(30).bucket("unsplash-import"));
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
