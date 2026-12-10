use laravel::model::model;
use laravel::time::Timestamp;

use super::MembershipRole;

#[model]
pub struct Invitation {
    pub id: u64,
    pub organization_id: Option<u64>,
    pub inviter_id: u64,
    pub email: String,
    pub role: Option<MembershipRole>,
    #[serde(skip)]
    pub token_digest: String,
    pub expires_at: Timestamp,
    pub accepted_at: Option<Timestamp>,
    pub cancelled_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Invitation {
    pub fn status(&self, now: Timestamp) -> &'static str {
        if self.accepted_at.is_some() {
            "accepted"
        } else if self.cancelled_at.is_some() {
            "cancelled"
        } else if self.expires_at <= now {
            "expired"
        } else {
            "pending"
        }
    }
}
