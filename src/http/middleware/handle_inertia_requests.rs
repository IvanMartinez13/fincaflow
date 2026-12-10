use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::models::{User, UserPolicy};
use serde_json::json;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let platform_admin = match user {
            Some(user) if user.can(UserPolicy::administer, ()).await? => Some(json!({
                "name": user.name,
                "email": user.email,
            })),
            _ => None,
        };
        Ok(props! {
            platformAdmin => platform_admin,
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}
