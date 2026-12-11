use laravel::auth::Authenticated;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use serde_json::json;

use crate::http::active_organization;
use crate::http::workspace::Workspace;
use crate::models::{Incident, IncidentStatus, MembershipRole, Owner, User};

use super::active_organizations;

#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>, session: Session) -> laravel::Result<Response> {
    let active = active_organization::resolve(&user, &session).await?;
    let workspace = Workspace::load(&user, active.as_ref()).await?;
    if active.is_none() && !workspace.organizations.is_empty() {
        return Ok(redirect!(active_organizations::index).into_response());
    }

    let organization = active.as_ref().map(|membership| {
        json!({
            "name": membership.organization.name,
            "slug": membership.organization.slug,
            "role": membership.role,
            "canViewMembers": workspace.can_view_members,
        })
    });

    let community_count = match active.as_ref() {
        Some(membership) => Some(super::communities::accessible(membership).count().await?),
        None => None,
    };
    let property_count = match active.as_ref() {
        Some(membership) => super::properties::accessible(membership).await?.count().await?,
        None => 0,
    };
    let incident_count = match active.as_ref() {
        Some(membership) => super::incidents::accessible(membership).await?.count().await?,
        None => 0,
    };
    let open_incident_count = match active.as_ref() {
        Some(membership) => {
            super::incidents::accessible(membership)
                .await?
                .filter(Incident::status.is_in([
                    IncidentStatus::Open,
                    IncidentStatus::InProgress,
                    IncidentStatus::Pending,
                ]))
                .count()
                .await?
        }
        None => 0,
    };
    let owner_count = match active.as_ref() {
        Some(membership) if matches!(membership.role, MembershipRole::Owner | MembershipRole::Admin) => {
            Owner::query()
                .filter(Owner::organization_id.eq(membership.organization_id))
                .count()
                .await?
        }
        _ => 0,
    };
    let document_count = match active.as_ref() {
        Some(membership) => super::documents::visible(membership).await?.count().await?,
        None => 0,
    };
    let page = inertia::render(
        "Dashboard",
        props! {
            userName => &user.name,
            userEmail => &user.email,
            organization => organization,
            communityCount => community_count,
            propertyCount => property_count,
            ownerCount => owner_count,
            documentCount => document_count,
            incidentCount => incident_count,
            openIncidentCount => open_incident_count,
            workspace => workspace,
        },
    );

    Ok(page.into_response())
}
