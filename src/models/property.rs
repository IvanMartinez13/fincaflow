use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use super::{
    Community, Document, Incident, MembershipRole, Organization, OrganizationMembership, PropertyOwnership, User,
};

#[model]
pub struct Property {
    pub id: u64,
    pub organization_id: u64,
    pub community_id: u64,
    pub reference: String,
    pub property_type: PropertyType,
    pub name: Option<String>,
    pub block: Option<String>,
    pub staircase: Option<String>,
    pub floor: Option<String>,
    pub door: Option<String>,
    pub cadastral_reference: Option<String>,
    pub built_area: Option<Decimal>,
    pub usable_area: Option<Decimal>,
    pub participation_coefficient: Option<Decimal>,
    pub status: PropertyStatus,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub community: BelongsTo<Community>,
    #[has_many]
    pub ownerships: HasMany<PropertyOwnership>,
    #[has_many]
    pub incidents: HasMany<Incident>,
    #[has_many]
    pub documents: HasMany<Document>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PropertyType {
    Residential,
    Commercial,
    Garage,
    Storage,
    Office,
    Other,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PropertyStatus {
    Active,
    Inactive,
    Archived,
}

pub struct PropertyPolicy;
#[policy]
impl PropertyPolicy {
    pub fn manage(user: &User, membership: &OrganizationMembership) -> bool {
        membership.is_active_for(user) && matches!(membership.role, MembershipRole::Owner | MembershipRole::Admin)
    }
    pub fn view(user: &User, property: &Property, membership: &OrganizationMembership, assigned: &bool) -> bool {
        membership.is_active_for(user)
            && property.organization_id == membership.organization_id
            && (matches!(membership.role, MembershipRole::Owner | MembershipRole::Admin) || *assigned)
    }
    pub fn update(user: &User, property: &Property, membership: &OrganizationMembership, assigned: &bool) -> bool {
        membership.is_active_for(user)
            && property.organization_id == membership.organization_id
            && (matches!(membership.role, MembershipRole::Owner | MembershipRole::Admin)
                || (membership.role == MembershipRole::Manager && *assigned))
    }
}
#[factory(Property)]
pub struct PropertyFactory;
impl PropertyFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Property> {
        create!(Property {
            organization: Organization::factory(),
            community: Community::factory(),
            reference: "1A",
            property_type: PropertyType::Residential,
            status: PropertyStatus::Active
        })
    }
}
