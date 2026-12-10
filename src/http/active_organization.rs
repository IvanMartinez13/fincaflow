use laravel::prelude::*;

use crate::models::{Organization, OrganizationMembership, OrganizationPolicy, User};

const SESSION_KEY: &str = "active_organization_id";

pub async fn resolve(user: &User, session: &Session) -> laravel::Result<Option<OrganizationMembership>> {
    let Some(id) = session.get::<u64>(SESSION_KEY).filter(|id| i64::try_from(*id).is_ok()) else {
        clear(session);
        return Ok(None);
    };

    let membership = OrganizationMembership::available_to(user)
        .filter(OrganizationMembership::organization_id.eq(id))
        .with(OrganizationMembership::organization)
        .first()
        .await?;

    if let Some(membership) = membership
        && user
            .can(OrganizationPolicy::access, (&*membership.organization, &membership))
            .await?
    {
        return Ok(Some(membership));
    }

    clear(session);
    Ok(None)
}

pub async fn require(user: &User, session: &Session, slug: &str) -> laravel::Result<OrganizationMembership> {
    resolve(user, session)
        .await?
        .filter(|membership| membership.organization.slug == slug)
        .or_abort(404)
}

pub async fn select(user: &User, session: &Session, slug: &str) -> laravel::Result<()> {
    let membership = OrganizationMembership::available_to(user)
        .has_where(OrganizationMembership::organization, Organization::slug.eq(slug))
        .with(OrganizationMembership::organization)
        .first()
        .await?
        .or_abort(404)?;

    user.authorize(OrganizationPolicy::access, (&*membership.organization, &membership))
        .await?;
    session.put(SESSION_KEY, membership.organization_id);

    Ok(())
}

pub fn clear(session: &Session) {
    session.forget(SESSION_KEY);
}
