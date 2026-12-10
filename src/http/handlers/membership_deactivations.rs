use laravel::auth::Authenticated;
use laravel::inertia::Inertia;
use laravel::prelude::*;

use crate::actions::organization_memberships;
use crate::http::active_organization;
use crate::models::{OrganizationMembershipPolicy, User};

use super::{dashboard, organization_members};

pub async fn store(
    user: Authenticated<User>,
    session: Session,
    inertia: Inertia,
    Params((slug, membership_id)): Params<(String, u64)>,
) -> laravel::Result<Redirect> {
    if i64::try_from(membership_id).is_err() {
        return Err(laravel::abort(404));
    }

    let active = active_organization::require(&user, &session, &slug).await?;
    user.authorize(OrganizationMembershipPolicy::deactivate, &active)
        .await?;

    let deactivated = organization_memberships::deactivate(&user, active.organization_id, membership_id).await?;
    if deactivated.user_id == user.id {
        active_organization::clear(&session);
        inertia.clear_history();
        return Ok(redirect!(dashboard::show));
    }

    Ok(redirect!(organization_members::index, slug).with("status", "Se ha desactivado la membresía."))
}
