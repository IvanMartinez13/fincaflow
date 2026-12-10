use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    active_organizations, dashboard, membership_deactivations, organization_members, password_reset_links, passwords,
    sessions,
};

pub fn routes(route: &mut Router) {
    route.get("/", async || redirect!(dashboard::show));

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route
            .post("/login", sessions::store)
            .middleware(Throttle::per_minute(20).bucket("login"));

        route.get("/forgot-password", password_reset_links::create);
        route
            .post("/forgot-password", password_reset_links::store)
            .middleware(Throttle::per_minute(5).bucket("password-reset-links"));

        route.get("/reset-password/{token}", passwords::edit);
        route
            .post("/reset-password", passwords::update)
            .middleware(Throttle::per_minute(5).bucket("password-resets"));
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.get("/organizations", active_organizations::index);
        route.post("/active-organization", active_organizations::store);
        route.get("/organizations/{slug}/members", organization_members::index);
        route.post(
            "/organizations/{slug}/members/{membership_id}/deactivation",
            membership_deactivations::store,
        );
        route.post("/logout", sessions::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
