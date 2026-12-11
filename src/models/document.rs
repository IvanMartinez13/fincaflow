use super::{Community, Incident, Organization, Owner, Property, User};
use laravel::auth::policy;
use laravel::model::{BelongsTo, model};
use laravel::prelude::Enum;
use laravel::time::{Timestamp, civil::Date};
use serde::{Deserialize, Serialize};

#[model]
pub struct Document {
    pub id: u64,
    pub organization_id: u64,
    pub community_id: Option<u64>,
    pub property_id: Option<u64>,
    pub incident_id: Option<u64>,
    pub owner_id: Option<u64>,
    pub uploaded_by_user_id: u64,
    pub title: String,
    pub description: Option<String>,
    pub category: DocumentCategory,
    pub original_filename: String,
    pub storage_path: String,
    pub disk: String,
    pub mime_type: String,
    pub size_bytes: u64,
    pub document_date: Option<Date>,
    pub status: DocumentStatus,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub community: BelongsTo<Option<Community>>,
    #[belongs_to]
    pub property: BelongsTo<Option<Property>>,
    #[belongs_to]
    pub incident: BelongsTo<Option<Incident>>,
    #[belongs_to]
    pub owner: BelongsTo<Option<Owner>>,
    #[belongs_to(foreign_key = "uploaded_by_user_id")]
    pub uploader: BelongsTo<User>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DocumentCategory {
    Minutes,
    Contract,
    Invoice,
    Quotation,
    Insurance,
    Certificate,
    Maintenance,
    Photograph,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DocumentStatus {
    Active,
    Archived,
}

pub struct DocumentPolicy;

#[policy]
impl DocumentPolicy {
    pub fn view(user: &User, document: &Document, membership: &super::OrganizationMembership, assigned: &bool) -> bool {
        membership.is_active_for(user)
            && document.organization_id == membership.organization_id
            && if document.owner_id.is_some() || document.community_id.is_none() {
                matches!(
                    membership.role,
                    super::MembershipRole::Owner | super::MembershipRole::Admin
                )
            } else {
                matches!(
                    membership.role,
                    super::MembershipRole::Owner | super::MembershipRole::Admin
                ) || *assigned
            }
    }

    pub fn manage(user: &User, membership: &super::OrganizationMembership, assigned: &bool) -> bool {
        membership.is_active_for(user)
            && (matches!(
                membership.role,
                super::MembershipRole::Owner | super::MembershipRole::Admin
            ) || (membership.role == super::MembershipRole::Manager && *assigned))
    }
}
