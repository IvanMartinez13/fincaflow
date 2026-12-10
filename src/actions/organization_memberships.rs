use laravel::db;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use super::administration;
use crate::models::{
    MembershipRole, MembershipStatus, Organization, OrganizationMembership, OrganizationMembershipPolicy,
    OrganizationPolicy, User,
};

pub async fn deactivate(
    user: &User,
    organization_id: u64,
    membership_id: u64,
) -> laravel::Result<OrganizationMembership> {
    change(user, organization_id, membership_id, None, MembershipStatus::Inactive).await
}

pub async fn change(
    user: &User,
    organization_id: u64,
    membership_id: u64,
    role: Option<MembershipRole>,
    status: MembershipStatus,
) -> laravel::Result<OrganizationMembership> {
    db::transaction(async |_| {
        administration::lock().await?;
        let organization = locked_organization(organization_id).await?;
        let current = administration::current_actor(user).await?;
        let (user, actor) = active_actor(current.id, &organization).await?;
        user.authorize(OrganizationMembershipPolicy::deactivate, &actor).await?;

        let mut membership = organization
            .memberships()
            .filter(OrganizationMembership::id.eq(membership_id))
            .with(OrganizationMembership::user)
            .first()
            .await?
            .or_abort(404)?;
        let role = role.unwrap_or(membership.role);

        if status == MembershipStatus::Active && !membership.user.is_active {
            invalid!(membership => "Activa la cuenta de esta persona antes de reactivar su membresía.");
        }

        if membership.role == MembershipRole::Owner
            && membership.status == MembershipStatus::Active
            && (role != MembershipRole::Owner || status != MembershipStatus::Active)
            && !organization
                .memberships()
                .filter(OrganizationMembership::role.eq(MembershipRole::Owner))
                .filter(OrganizationMembership::status.eq(MembershipStatus::Active))
                .filter(OrganizationMembership::id.ne(membership.id))
                .has_where(OrganizationMembership::user, User::is_active.eq(true))
                .exists()
                .await?
        {
            invalid!(membership => "La organización debe conservar al menos un titular activo.");
        }

        update!(membership {
            role: role,
            status: status
        })
        .await?;
        Ok(membership)
    })
    .await
}

pub async fn locked_organization(id: u64) -> laravel::Result<Organization> {
    Organization::query()
        .filter(Organization::id.eq(id))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)
}

pub async fn active_actor(
    user_id: u64,
    organization: &Organization,
) -> laravel::Result<(User, OrganizationMembership)> {
    let user = User::find(user_id).await?.or_abort(404)?;
    let membership = organization
        .memberships()
        .filter(OrganizationMembership::user_id.eq(user_id))
        .first()
        .await?
        .or_abort(404)?;
    user.authorize(OrganizationPolicy::access, (organization, &membership))
        .await?;
    Ok((user, membership))
}
