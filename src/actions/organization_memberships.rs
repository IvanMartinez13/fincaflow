use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{
    MembershipRole, MembershipStatus, Organization, OrganizationMembership, OrganizationMembershipPolicy,
    OrganizationPolicy, User,
};

pub async fn deactivate(
    user: &User,
    organization_id: u64,
    membership_id: u64,
) -> laravel::Result<OrganizationMembership> {
    db::transaction(async |_| {
        // All owner changes must take this lock before checking how many active owners remain.
        let organization = Organization::query()
            .filter(Organization::id.eq(organization_id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;

        let actor = organization
            .memberships()
            .filter(OrganizationMembership::user_id.eq(user.id))
            .first()
            .await?
            .or_abort(404)?;
        user.authorize(OrganizationPolicy::access, (&organization, &actor))
            .await?;
        user.authorize(OrganizationMembershipPolicy::deactivate, &actor).await?;

        let mut membership = organization
            .memberships()
            .filter(OrganizationMembership::id.eq(membership_id))
            .first()
            .await?
            .or_abort(404)?;

        if membership.status == MembershipStatus::Inactive {
            return Ok(membership);
        }

        if membership.role == MembershipRole::Owner
            && !organization
                .memberships()
                .filter(OrganizationMembership::role.eq(MembershipRole::Owner))
                .filter(OrganizationMembership::status.eq(MembershipStatus::Active))
                .filter(OrganizationMembership::id.ne(membership.id))
                .exists()
                .await?
        {
            invalid!(membership => "La organización debe conservar al menos un titular activo.");
        }

        update!(membership {
            status: MembershipStatus::Inactive
        })
        .await?;
        Ok(membership)
    })
    .await
}
