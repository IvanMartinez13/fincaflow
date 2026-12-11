use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::Enum;
use laravel::time::{Timestamp, civil::Date};
use serde::{Deserialize, Serialize};

use super::{Document, Incident, MembershipRole, Organization, OrganizationMembership, User};

#[model]
pub struct Community {
    pub id: u64,
    pub organization_id: u64,
    pub name: String,
    pub code: String,
    pub tax_id: Option<String>,
    pub address: String,
    pub postal_code: String,
    pub city: String,
    pub province: String,
    pub country: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub management_start_date: Option<Date>,
    pub management_end_date: Option<Date>,
    pub status: CommunityStatus,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[has_many]
    pub assignments: HasMany<CommunityAssignment>,
    #[has_many]
    pub incidents: HasMany<Incident>,
    #[has_many]
    pub documents: HasMany<Document>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CommunityStatus {
    Active,
    Inactive,
    Archived,
}

#[model]
pub struct CommunityAssignment {
    pub id: u64,
    pub organization_id: u64,
    pub community_id: u64,
    pub organization_membership_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub community: BelongsTo<Community>,
    #[belongs_to]
    pub organization_membership: BelongsTo<OrganizationMembership>,
}

pub struct CommunityPolicy;

#[policy]
impl CommunityPolicy {
    pub fn manage(user: &User, membership: &OrganizationMembership) -> bool {
        membership.is_active_for(user) && matches!(membership.role, MembershipRole::Owner | MembershipRole::Admin)
    }

    pub fn view(user: &User, community: &Community, membership: &OrganizationMembership, assigned: &bool) -> bool {
        membership.is_active_for(user)
            && membership.organization_id == community.organization_id
            && (matches!(membership.role, MembershipRole::Owner | MembershipRole::Admin) || *assigned)
    }

    pub fn update(user: &User, community: &Community, membership: &OrganizationMembership, assigned: &bool) -> bool {
        membership.is_active_for(user)
            && membership.organization_id == community.organization_id
            && (matches!(membership.role, MembershipRole::Owner | MembershipRole::Admin)
                || (membership.role == MembershipRole::Manager && *assigned))
    }
}

#[factory(Community)]
pub struct CommunityFactory;

impl CommunityFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Community> {
        create!(Community {
            organization: Organization::factory(),
            name: format!("Comunidad {}", fake.last_name()),
            code: fake.unique().alphanumeric(20),
            address: "Calle Mayor 1",
            postal_code: "28001",
            city: "Madrid",
            province: "Madrid",
            country: "España",
            status: CommunityStatus::Active,
        })
    }
}
