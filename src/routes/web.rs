use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{auth, welcome, workspaces};

pub fn routes(route: &mut Router) {
    route.get("/register", auth::show_register);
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
