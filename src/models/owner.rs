use super::{Document, MembershipRole, Organization, OrganizationMembership, PropertyOwnership, User};
use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[model]
pub struct Owner {
    pub id: u64,
    pub organization_id: u64,
    pub owner_type: OwnerType,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub company_name: Option<String>,
    pub tax_id: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub postal_code: Option<String>,
    pub city: Option<String>,
    pub province: Option<String>,
    pub country: Option<String>,
    pub preferred_language: String,
    pub status: OwnerStatus,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[has_many]
    pub ownerships: HasMany<PropertyOwnership>,
    #[has_many]
    pub documents: HasMany<Document>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OwnerType {
    Individual,
    Company,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum OwnerStatus {
    Active,
    Inactive,
    Archived,
}
pub struct OwnerPolicy;
#[policy]
impl OwnerPolicy {
    pub fn manage(user: &User, membership: &OrganizationMembership) -> bool {
        membership.is_active_for(user) && matches!(membership.role, MembershipRole::Owner | MembershipRole::Admin)
    }
    pub fn view(user: &User, owner: &Owner, membership: &OrganizationMembership, related: &bool) -> bool {
        membership.is_active_for(user)
            && owner.organization_id == membership.organization_id
            && (matches!(membership.role, MembershipRole::Owner | MembershipRole::Admin) || *related)
    }
}
#[factory(Owner)]
pub struct OwnerFactory;
impl OwnerFactory {
    fn definition(_: &mut Faker) -> impl IntoCreate<Owner> {
        create!(Owner {
            organization: Organization::factory(),
            owner_type: OwnerType::Individual,
            first_name: "Ana",
            last_name: "García",
            preferred_language: "es",
            status: OwnerStatus::Active
        })
    }
}
