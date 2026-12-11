use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::TokenMismatch;
use laravel::prelude::Redirect;
use laravel::{Application, inertia};

use crate::config::{documents, mail};
use crate::http::middleware::{HandleInertiaRequests, protect_private_pages};
use crate::models::ActiveUsers;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_config(|config, env| {
            mail::configure(config, env);
            documents::configure(config, env);
        })
        .with_services(mail::register)
        .with_auth(|auth, _| {
            auth.session::<ActiveUsers>();
        })
        .with_errors(|errors, _| {
            errors.dont_flash(["token"]);
            errors.render(|_: &TokenMismatch, request, _| {
                if request.header("X-Inertia").is_some() {
                    return Some(
                        Redirect::back()
                            .status(303)
                            .with("status", "La página ha caducado. Vuelve a intentarlo."),
                    );
                }

                None
            });
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(protect_private_pages);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
