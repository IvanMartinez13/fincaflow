use laravel::auth::{Access, policy};
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use super::{OrganizationMembership, User};

#[model]
pub struct Organization {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub status: OrganizationStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub memberships: HasMany<OrganizationMembership>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OrganizationStatus {
    Active,
    Inactive,
}

pub struct OrganizationPolicy;

#[policy]
impl OrganizationPolicy {
    pub fn access(user: &User, organization: &Organization, membership: &OrganizationMembership) -> Access {
        if membership.organization_id == organization.id
            && organization.status == OrganizationStatus::Active
            && membership.is_active_for(user)
        {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(Organization)]
pub struct OrganizationFactory;

impl OrganizationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Organization> {
        create!(Organization {
            name: format!("Gestoría {}", fake.last_name()),
            slug: format!("gestoria-{}", fake.unique().alphanumeric(24).to_ascii_lowercase()),
            status: OrganizationStatus::Active,
        })
    }

    pub fn inactive(self) -> Self {
        self.state(|organization, _| organization.status(OrganizationStatus::Inactive))
    }
}
