pub mod active_organizations;
pub mod admin;
pub mod communities;
pub mod dashboard;
pub mod documents;
pub mod incidents;
pub mod invitation_acceptances;
pub mod invitation_resends;
pub mod invitations;
pub mod membership_deactivations;
pub mod organization_members;
pub mod owners;
pub mod password_reset_links;
pub mod passwords;
pub mod properties;
pub mod property_ownerships;
pub mod sessions;

pub fn supported_id(id: u64) -> laravel::Result<u64> {
    i64::try_from(id).map(|_| id).map_err(|_| laravel::abort(404))
}
