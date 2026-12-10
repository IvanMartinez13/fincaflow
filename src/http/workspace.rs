use laravel::prelude::*;
use serde::Serialize;

use crate::models::{MembershipRole, OrganizationMembership, OrganizationMembershipPolicy, User};

#[derive(Serialize)]
pub struct OrganizationOption {
    name: String,
    slug: String,
    role: MembershipRole,
}

impl From<&OrganizationMembership> for OrganizationOption {
    fn from(membership: &OrganizationMembership) -> Self {
        Self {
            name: membership.organization.name.clone(),
            slug: membership.organization.slug.clone(),
            role: membership.role,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Workspace<'a> {
    user_name: &'a str,
    user_email: &'a str,
    pub organizations: Vec<OrganizationOption>,
    active: Option<OrganizationOption>,
    pub can_view_members: bool,
    pub can_manage_owners: bool,
    pub can_view_owners: bool,
}

impl<'a> Workspace<'a> {
    pub async fn load(user: &'a User, active: Option<&OrganizationMembership>) -> laravel::Result<Self> {
        let memberships = OrganizationMembership::available_to(user)
            .with(OrganizationMembership::organization)
            .order_by(OrganizationMembership::organization_id)
            .get()
            .await?;

        let can_view_members = match active {
            Some(membership) => user.can(OrganizationMembershipPolicy::view_any, membership).await?,
            None => false,
        };
        let can_manage_owners = match active {
            Some(membership) => user.can(crate::models::OwnerPolicy::manage, membership).await?,
            None => false,
        };
        let can_view_owners = active.is_some();

        Ok(Self {
            user_name: &user.name,
            user_email: &user.email,
            organizations: memberships.iter().map(OrganizationOption::from).collect(),
            active: active.map(OrganizationOption::from),
            can_view_members,
            can_manage_owners,
            can_view_owners,
        })
    }
}
