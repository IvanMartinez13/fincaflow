use super::{Organization, Owner, Property};
use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, civil::Date};

#[model]
pub struct PropertyOwnership {
    pub id: u64,
    pub organization_id: u64,
    pub property_id: u64,
    pub owner_id: u64,
    pub ownership_percentage: Decimal,
    pub start_date: Date,
    pub end_date: Option<Date>,
    pub is_primary_contact: bool,
    pub notes: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    #[belongs_to]
    pub organization: BelongsTo<Organization>,
    #[belongs_to]
    pub property: BelongsTo<Property>,
    #[belongs_to]
    pub owner: BelongsTo<Owner>,
}
