use laravel::auth::Authenticated;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::actions::dashboard::{self, Overview, Period};
use crate::http::{active_organization, workspace::Workspace};
use crate::models::{Community, CommunityPolicy, MembershipRole, PropertyPolicy, User};

use super::active_organizations;

#[laravel::query]
pub struct Filters {
    period: Option<String>,
    community_id: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DashboardFilters {
    period: Period,
    community_id: Option<String>,
}

#[derive(Serialize)]
struct CommunityOption {
    id: String,
    name: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Organization<'a> {
    name: &'a str,
    slug: &'a str,
    role: MembershipRole,
    can_view_members: bool,
}

#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct QuickActions {
    community: bool,
    property: bool,
    owner: bool,
    incident: bool,
    general_document: bool,
    community_document: bool,
    incident_document: bool,
}

#[laravel::auth::page(home)]
pub async fn show(
    user: Authenticated<User>,
    session: Session,
    Query(filters): Query<Filters>,
) -> laravel::Result<Response> {
    let active = active_organization::resolve(&user, &session).await?;
    let workspace = Workspace::load(&user, active.as_ref()).await?;
    if active.is_none() && !workspace.organizations.is_empty() {
        return Ok(redirect!(active_organizations::index).into_response());
    }

    let period = Period::parse(filters.period.as_deref())?;
    let selected_id = filters
        .community_id
        .map(|value| value.parse::<u64>().map_err(|_| laravel::abort(404)))
        .transpose()?;
    let organization = active.as_ref().map(|membership| Organization {
        name: &membership.organization.name,
        slug: &membership.organization.slug,
        role: membership.role,
        can_view_members: workspace.can_view_members,
    });

    let mut overview = Overview::default();
    let mut communities = Vec::new();
    let mut actions = QuickActions::default();
    if let Some(membership) = active.as_ref() {
        let options: Vec<(u64, String)> = super::communities::accessible(membership)
            .order_by(Community::name)
            .order_by(Community::id)
            .select_column(Community::id)
            .add_select([Community::name])
            .get()
            .await?;
        if selected_id.is_some_and(|id| !options.iter().any(|(allowed, _)| *allowed == id)) {
            return Err(laravel::abort(404));
        }

        let ids: Vec<_> = options.iter().map(|(id, _)| *id).collect();
        let manages_communities = user.can(CommunityPolicy::manage, membership).await?;
        let has_community = !ids.is_empty();
        actions = QuickActions {
            community: manages_communities,
            property: has_community && user.can(PropertyPolicy::manage, membership).await?,
            owner: workspace.can_manage_owners,
            incident: has_community,
            general_document: manages_communities,
            community_document: has_community && membership.role == MembershipRole::Manager,
            incident_document: has_community && membership.role == MembershipRole::Employee,
        };
        overview = dashboard::overview(membership, &ids, selected_id, manages_communities, period).await?;
        communities = options
            .into_iter()
            .map(|(id, name)| CommunityOption {
                id: id.to_string(),
                name,
            })
            .collect();
    } else if selected_id.is_some() {
        return Err(laravel::abort(404));
    }

    let filters = DashboardFilters {
        period,
        community_id: selected_id.map(|id| id.to_string()),
    };
    let page = inertia::render(
        "Dashboard",
        props! {
            userName => &user.name,
            userEmail => &user.email,
            organization => organization,
            communityCount => active.as_ref().map(|_| overview.community_count),
            propertyCount => overview.property_count,
            ownerCount => overview.owner_count,
            documentCount => overview.document_count,
            incidentCount => overview.incident_count,
            openIncidentCount => overview.open_incidents,
            overview => overview,
            communities => communities,
            filters => filters,
            actions => actions,
            workspace => workspace,
        },
    );
    Ok(page.into_response())
}
