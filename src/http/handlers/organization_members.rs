use laravel::auth::Authenticated;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::actions::organization_memberships;
use crate::http::active_organization;
use crate::http::workspace::Workspace;
use crate::models::{MembershipRole, MembershipStatus, OrganizationMembership, OrganizationMembershipPolicy, User};

#[laravel::query]
pub struct Filters {
    #[validate(max_length(100))]
    q: Option<String>,
    role: Option<MembershipRole>,
    status: Option<MembershipStatus>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct MembershipForm {
    #[validate(invalid = "Selecciona un rol válido.")]
    role: MembershipRole,
    #[validate(invalid = "Selecciona un estado válido.")]
    status: MembershipStatus,
}

pub async fn index(
    user: Authenticated<User>,
    session: Session,
    Params(slug): Params<String>,
    Query(filters): Query<Filters>,
) -> laravel::Result<Page> {
    let active = active_organization::require(&user, &session, &slug).await?;
    user.authorize(OrganizationMembershipPolicy::view_any, &active).await?;
    let workspace = Workspace::load(&user, Some(&active)).await?;

    let members = active
        .organization
        .memberships()
        .filter(
            filters
                .q
                .as_deref()
                .map(|q| OrganizationMembership::user.exists_where(User::name.contains(q) | User::email.contains(q))),
        )
        .filter(filters.role.map(|role| OrganizationMembership::role.eq(role)))
        .filter(filters.status.map(|status| OrganizationMembership::status.eq(status)))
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
            canInvite => user.can(OrganizationMembershipPolicy::invite, (&active, &MembershipRole::Employee)).await?,
            filters => json!({ "q": filters.q, "role": filters.role, "status": filters.status }),
            workspace => workspace,
        },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    session: Session,
    inertia: Inertia,
    Params((slug, id)): Params<(String, u64)>,
    Valid(input): Valid<MembershipForm>,
) -> laravel::Result<Redirect> {
    let active = active_organization::require(&user, &session, &slug).await?;
    let membership = organization_memberships::change(
        &user,
        active.organization_id,
        super::supported_id(id)?,
        Some(input.role),
        input.status,
    )
    .await?;
    if membership.user_id == user.id {
        if membership.status == MembershipStatus::Inactive {
            active_organization::clear(&session);
        }
        inertia.clear_history();
        return Ok(redirect!(super::dashboard::show).with("status", "Tu membresía se ha actualizado."));
    }
    Ok(redirect!(index, slug).with("status", "Membresía actualizada."))
}
