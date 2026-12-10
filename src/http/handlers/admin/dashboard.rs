use laravel::inertia::{self, Page, props};

use crate::models::{Invitation, Organization, OrganizationStatus, User};

pub async fn show() -> laravel::Result<Page> {
    let organizations = Organization::query()
        .filter(Organization::status.eq(OrganizationStatus::Active))
        .count()
        .await?;
    let users = User::query().filter(User::is_active.eq(true)).count().await?;
    let superadmins = User::query()
        .filter(User::is_active.eq(true) & User::is_superadmin.eq(true))
        .count()
        .await?;
    let invitations = Invitation::query()
        .filter(
            Invitation::organization_id.is_null()
                & Invitation::accepted_at.is_null()
                & Invitation::cancelled_at.is_null()
                & Invitation::expires_at.gt(laravel::now()),
        )
        .count()
        .await?;

    Ok(inertia::render(
        "Admin/Dashboard",
        props! { organizations => organizations, users => users, superadmins => superadmins, invitations => invitations },
    ))
}
