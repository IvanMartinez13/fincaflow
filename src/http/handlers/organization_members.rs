use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::http::active_organization;
use crate::http::workspace::Workspace;
use crate::models::{OrganizationMembership, OrganizationMembershipPolicy, User};

pub async fn index(user: Authenticated<User>, session: Session, Params(slug): Params<String>) -> laravel::Result<Page> {
    let active = active_organization::require(&user, &session, &slug).await?;
    user.authorize(OrganizationMembershipPolicy::view_any, &active).await?;
    let workspace = Workspace::load(&user, Some(&active)).await?;

    let members = active
        .organization
        .memberships()
        .with(OrganizationMembership::user)
        .order_by(OrganizationMembership::id)
        .simple_paginate(25)
        .await?
        .map(|membership| {
            json!({
                "id": membership.id.to_string(),
                "name": membership.user.name,
                "email": membership.user.email,
                "role": membership.role,
                "status": membership.status,
            })
        });

    Ok(inertia::render(
        "Organizations/Members",
        props! {
            organization => json!({ "name": active.organization.name, "slug": active.organization.slug }),
            members => members,
            canDeactivate => user.can(OrganizationMembershipPolicy::deactivate, &active).await?,
            workspace => workspace,
        },
    ))
}
