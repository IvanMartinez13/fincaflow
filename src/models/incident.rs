use super::{Community, Document, Organization, OrganizationMembership, Property, User};
use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::Enum;
use laravel::time::{Timestamp, civil::Date};
use serde::{Deserialize, Serialize};

#[model]
pub struct Incident {
    pub id: u64,
    pub organization_id: u64,
    pub community_id: u64,
    pub property_id: Option<u64>,
    pub reference: String,
    pub title: String,
    pub description: String,
    pub category: IncidentCategory,
    pub priority: IncidentPriority,
    pub status: IncidentStatus,
    pub reported_by_user_id: u64,
    pub assigned_membership_id: Option<u64>,
    pub reported_at: Timestamp,
    pub due_date: Option<Date>,
    pub resolved_at: Option<Timestamp>,
    pub closed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub community: BelongsTo<Community>,
    #[belongs_to]
    pub property: BelongsTo<Option<Property>>,
    #[belongs_to(foreign_key = "reported_by_user_id")]
    pub reporter: BelongsTo<User>,
    #[belongs_to(foreign_key = "assigned_membership_id")]
    pub assignee: BelongsTo<Option<OrganizationMembership>>,
    #[has_many]
    pub activities: HasMany<IncidentActivity>,
    #[has_many]
    pub documents: HasMany<Document>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum IncidentStatus {
    Open,
    InProgress,
    Pending,
    Resolved,
    Closed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum IncidentPriority {
    Low,
    Medium,
    High,
    Urgent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum IncidentCategory {
    Plumbing,
    Electricity,
    Elevator,
    Maintenance,
    Cleaning,
    Security,
    Coexistence,
    Structural,
    Other,
}

#[model]
pub struct IncidentActivity {
    pub id: u64,
    pub organization_id: u64,
    pub community_id: u64,
    pub incident_id: u64,
    pub user_id: u64,
    pub organization_membership_id: u64,
    pub activity_type: IncidentActivityType,
    pub old_value: Option<String>,
    pub new_value: Option<String>,
    pub body: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub incident: BelongsTo<Incident>,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to(foreign_key = "organization_membership_id")]
    pub membership: BelongsTo<OrganizationMembership>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum IncidentActivityType {
    Created,
    StatusChanged,
    PriorityChanged,
    AssignmentChanged,
    Comment,
}

pub struct IncidentPolicy;

#[policy]
impl IncidentPolicy {
    pub fn view(user: &User, incident: &Incident, membership: &OrganizationMembership, assigned: &bool) -> bool {
        membership.is_active_for(user)
            && incident.organization_id == membership.organization_id
            && (matches!(
                membership.role,
                super::MembershipRole::Owner | super::MembershipRole::Admin
            ) || *assigned)
    }

    pub fn manage(user: &User, membership: &OrganizationMembership, assigned: &bool) -> bool {
        membership.is_active_for(user)
            && (matches!(
                membership.role,
                super::MembershipRole::Owner | super::MembershipRole::Admin
            ) || (membership.role == super::MembershipRole::Manager && *assigned))
    }
}

#[factory(Incident)]
pub struct IncidentFactory;

impl IncidentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Incident> {
        create!(Incident {
            organization: Organization::factory(),
            community: Community::factory(),
            reference: fake.unique().alphanumeric(16),
            title: "Incidencia de prueba",
            description: "Descripción de prueba",
            category: IncidentCategory::Maintenance,
            priority: IncidentPriority::Medium,
            status: IncidentStatus::Open,
            reporter: User::factory(),
            reported_at: laravel::now(),
        })
    }
}
