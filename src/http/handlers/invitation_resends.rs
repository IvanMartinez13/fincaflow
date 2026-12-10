use laravel::prelude::*;

use crate::actions::invitations::{self, Scope};
use crate::http::active_organization;
use crate::models::User;

use super::supported_id;

pub async fn store_admin(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<Redirect> {
    invitations::resend(&user, Scope::Platform, supported_id(id)?).await?;
    Ok(redirect!(super::invitations::index_admin).with("status", "Invitación reenviada."))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Params((slug, id)): Params<(String, u64)>,
) -> laravel::Result<Redirect> {
    let active = active_organization::require(&user, &session, &slug).await?;
    invitations::resend(&user, Scope::Organization(active.organization_id), supported_id(id)?).await?;
    Ok(redirect!(super::invitations::index, slug).with("status", "Invitación reenviada."))
}
