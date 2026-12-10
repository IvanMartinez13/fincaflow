use laravel::auth::policy;
use laravel::db::Builder;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use super::{Organization, OrganizationStatus, User};

#[model]
pub struct OrganizationMembership {
    pub id: u64,
    pub organization_id: u64,
    pub user_id: u64,
    pub role: MembershipRole,
    pub status: MembershipStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MembershipRole {
    Owner,
    Admin,
    Manager,
    Employee,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MembershipStatus {
    Active,
    Inactive,
}

impl OrganizationMembership {
    pub fn available_to(user: &User) -> Builder<Self> {
        user.organization_memberships()
            .filter(Self::status.eq(MembershipStatus::Active))
            .has_where(Self::organization, Organization::status.eq(OrganizationStatus::Active))
    }

    pub(super) fn is_active_for(&self, user: &User) -> bool {
        user.is_active && self.user_id == user.id && self.status == MembershipStatus::Active
    }
}

pub struct OrganizationMembershipPolicy;

#[policy]
impl OrganizationMembershipPolicy {
    pub fn view_any(user: &User, membership: &OrganizationMembership) -> bool {
        membership.is_active_for(user) && matches!(membership.role, MembershipRole::Owner | MembershipRole::Admin)
    }

    pub fn invite(user: &User, membership: &OrganizationMembership, role: &MembershipRole) -> bool {
        membership.is_active_for(user)
            && match membership.role {
                MembershipRole::Owner => true,
                MembershipRole::Admin => matches!(role, MembershipRole::Manager | MembershipRole::Employee),
                _ => false,
            }
    }

    pub fn deactivate(user: &User, membership: &OrganizationMembership) -> bool {
        membership.is_active_for(user) && membership.role == MembershipRole::Owner
    }
}

#[factory(OrganizationMembership)]
pub struct OrganizationMembershipFactory;

impl OrganizationMembershipFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<OrganizationMembership> {
        create!(OrganizationMembership {
            organization: Organization::factory(),
            user: User::factory(),
            role: MembershipRole::Employee,
            status: MembershipStatus::Active,
        })
    }

    pub fn role(self, role: MembershipRole) -> Self {
        self.state(move |membership, _| membership.role(role))
    }

    pub fn inactive(self) -> Self {
        self.state(|membership, _| membership.status(MembershipStatus::Inactive))
    }
}
