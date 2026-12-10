mod handle_inertia_requests;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

#[middleware]
pub async fn protect_private_pages(request: Request, next: Next) -> Response {
    next.run(request)
        .await
        .with_header("cache-control", "no-store")
        .with_header("referrer-policy", "same-origin")
}

#[middleware]
pub async fn require_superadmin(
    Authenticated(user): Authenticated<crate::models::User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    user.authorize(crate::models::UserPolicy::administer, ()).await?;
    Ok(next.run(request).await)
}
