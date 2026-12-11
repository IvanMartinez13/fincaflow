use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    active_organizations, admin, communities, dashboard, documents, incidents, invitation_acceptances,
    invitation_resends, invitations, membership_deactivations, organization_members, owners, password_reset_links,
    passwords, properties, property_ownerships, sessions,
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

    route.get("/invitations/accept", invitation_acceptances::show);
    route
        .post("/invitations/accept", invitation_acceptances::store)
        .middleware(Throttle::per_minute(10).bucket("invitation-acceptance"));
    route
        .prefix("/admin")
        .middleware((Authenticate, crate::http::middleware::require_superadmin))
        .group(|route| {
            route.get("/", admin::dashboard::show);
            route.get("/organizations", admin::organizations::index);
            route.get("/organizations/create", admin::organizations::create);
            route.post("/organizations", admin::organizations::store);
            route.get("/organizations/{id}", admin::organizations::show);
            route.get("/organizations/{id}/edit", admin::organizations::edit);
            route.patch("/organizations/{id}", admin::organizations::update);
            route.get("/users", admin::users::index);
            route.get("/users/{id}", admin::users::show);
            route.patch("/users/{id}", admin::users::update);
            route.patch("/users/{id}/access", admin::user_access::update);
            route.get("/invitations", invitations::index_admin);
            route
                .post("/invitations", invitations::store_admin)
                .middleware(Throttle::per_minute(15).bucket("admin-invitation-create"));
            route
                .post("/invitations/{id}/resends", invitation_resends::store_admin)
                .middleware(Throttle::per_minute(10).bucket("admin-invitation-resends"));
            route.delete("/invitations/{id}", invitations::destroy_admin);
        });

    route.middleware(Authenticate).group(|route| {
        route.get("/invitations/continue", invitation_acceptances::continue_after_login);
        route.get("/dashboard", dashboard::show);
        route.get("/incidents", incidents::index);
        route.get("/incidents/create", incidents::create);
        route.post("/incidents", incidents::store);
        route.get("/incidents/{id}", incidents::show);
        route.get("/incidents/{id}/edit", incidents::edit);
        route.patch("/incidents/{id}", incidents::update);
        route.patch("/incidents/{id}/status", incidents::status);
        route.patch("/incidents/{id}/assignment", incidents::assignment);
        route.post("/incidents/{id}/comments", incidents::comments);
        route.get("/documents", documents::index);
        route.get("/documents/create", documents::create);
        route
            .post("/documents", documents::store)
            .middleware(laravel::http::middleware::LimitUploads::bytes(
                (crate::config::documents::max_upload_bytes() + 1024 * 1024) as usize,
            ));
        route.get("/documents/{id}", documents::show);
        route.get("/documents/{id}/edit", documents::edit);
        route.patch("/documents/{id}", documents::update);
        route.get("/documents/{id}/download", documents::download);
        route.get("/documents/{id}/preview", documents::preview);
        route.patch("/documents/{id}/archive", documents::archive);
        route.patch("/documents/{id}/restore", documents::restore);
        route.get("/owners", owners::index);
        route.get("/owners/create", owners::create);
        route.post("/owners", owners::store);
        route.get("/owners/{id}", owners::show);
        route.get("/owners/{id}/edit", owners::edit);
        route.patch("/owners/{id}", owners::update);
        route.patch("/owners/{id}/status", owners::status);
        route.get("/properties", properties::index);
        route.get("/properties/create", properties::create);
        route.post("/properties", properties::store);
        route.get("/properties/{id}", properties::show);
        route.get("/properties/{id}/edit", properties::edit);
        route.patch("/properties/{id}", properties::update);
        route.patch("/properties/{id}/status", properties::status);
        route.get("/properties/{id}/ownerships/create", property_ownerships::create);
        route.post("/properties/{id}/ownerships", property_ownerships::store);
        route.post("/properties/{id}/ownerships/replace", property_ownerships::replace);
        route.get(
            "/properties/{id}/ownerships/{ownership_id}/edit",
            property_ownerships::edit,
        );
        route.patch(
            "/properties/{id}/ownerships/{ownership_id}",
            property_ownerships::update,
        );
        route.patch(
            "/properties/{id}/ownerships/{ownership_id}/end",
            property_ownerships::finish,
        );
        route.patch(
            "/properties/{id}/ownerships/{ownership_id}/primary",
            property_ownerships::primary,
        );
        route.get("/communities", communities::index);
        route.get("/communities/create", communities::create);
        route.post("/communities", communities::store);
        route.get("/communities/{id}", communities::show);
        route.get("/communities/{id}/edit", communities::edit);
        route.patch("/communities/{id}", communities::update);
        route.patch("/communities/{id}/status", communities::status);
        route.post("/communities/{id}/members/{member_id}", communities::assign);
        route.delete("/communities/{id}/members/{member_id}", communities::unassign);
        route.get("/organizations", active_organizations::index);
        route.post("/active-organization", active_organizations::store);
        route.get("/organizations/{slug}/members", organization_members::index);
        route.post(
            "/organizations/{slug}/members/{membership_id}/deactivation",
            membership_deactivations::store,
        );
        route.patch(
            "/organizations/{slug}/members/{membership_id}",
            organization_members::update,
        );
        route.get("/organizations/{slug}/invitations", invitations::index);
        route
            .post("/organizations/{slug}/invitations", invitations::store)
            .middleware(Throttle::per_minute(15).bucket("organization-invitation-create"));
        route
            .post(
                "/organizations/{slug}/invitations/{id}/resends",
                invitation_resends::store,
            )
            .middleware(Throttle::per_minute(10).bucket("organization-invitation-resends"));
        route.delete("/organizations/{slug}/invitations/{id}", invitations::destroy);
        route.post("/logout", sessions::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
