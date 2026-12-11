use crate::actions::incidents as incident_actions;
use crate::http::{active_organization, workspace::Workspace};
use crate::models::{
    Community, CommunityAssignment, Incident, IncidentActivity, IncidentCategory, IncidentPriority, IncidentStatus,
    MembershipRole, MembershipStatus, OrganizationMembership, Property, User,
};
use laravel::auth::Authenticated;
use laravel::db::Builder;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde_json::json;

#[laravel::query]
pub struct Filters {
    #[validate(max_length(100))]
    q: Option<String>,
    community_id: Option<u64>,
    property_id: Option<u64>,
    priority: Option<IncidentPriority>,
    status: Option<IncidentStatus>,
    category: Option<IncidentCategory>,
    assigned_membership_id: Option<u64>,
    follow_up: Option<String>,
    sort: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct IncidentForm {
    community_id: u64,
    property_id: Option<u64>,
    #[validate(required, max_length(255))]
    title: String,
    #[validate(required, max_length(12000))]
    description: String,
    category: IncidentCategory,
    priority: IncidentPriority,
    due_date: Option<Date>,
    assigned_membership_id: Option<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StatusForm {
    status: IncidentStatus,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AssignmentForm {
    assigned_membership_id: Option<u64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CommentForm {
    #[validate(required, max_length(4000))]
    body: String,
}

pub async fn accessible(membership: &OrganizationMembership) -> laravel::Result<Builder<Incident>> {
    let community_ids: Vec<_> = crate::http::handlers::communities::accessible(membership)
        .get()
        .await?
        .into_iter()
        .map(|community| community.id)
        .collect();
    Ok(Incident::query()
        .filter(Incident::organization_id.eq(membership.organization_id))
        .filter(Incident::community_id.is_in(community_ids)))
}

async fn active(user: &User, session: &Session) -> laravel::Result<OrganizationMembership> {
    active_organization::resolve(user, session).await?.or_abort(404)
}

async fn community(membership: &OrganizationMembership, id: u64) -> laravel::Result<Community> {
    crate::http::handlers::communities::accessible(membership)
        .filter(Community::id.eq(crate::http::handlers::supported_id(id)?))
        .first()
        .await?
        .or_abort(404)
}

async fn locate(user: &User, membership: &OrganizationMembership, id: u64, editing: bool) -> laravel::Result<Incident> {
    let incident = accessible(membership)
        .await?
        .filter(Incident::id.eq(crate::http::handlers::supported_id(id)?))
        .with((Incident::community, Incident::property, Incident::reporter))
        .with(Incident::assignee.with(OrganizationMembership::user))
        .first()
        .await?
        .or_abort(404)?;
    let assigned = CommunityAssignment::query()
        .filter(CommunityAssignment::organization_id.eq(membership.organization_id))
        .filter(CommunityAssignment::community_id.eq(incident.community_id))
        .filter(CommunityAssignment::organization_membership_id.eq(membership.id))
        .exists()
        .await?;
    if !user
        .can(crate::models::IncidentPolicy::view, (&incident, membership, &assigned))
        .await?
    {
        return Err(laravel::abort(404));
    }
    if editing && !can_manage(membership, assigned) {
        return Err(laravel::abort(403));
    }
    Ok(incident)
}

fn can_manage(membership: &OrganizationMembership, assigned: bool) -> bool {
    matches!(membership.role, MembershipRole::Owner | MembershipRole::Admin)
        || (membership.role == MembershipRole::Manager && assigned)
}

async fn active_communities(membership: &OrganizationMembership) -> laravel::Result<Vec<Community>> {
    crate::http::handlers::communities::accessible(membership).get().await
}

async fn active_properties(membership: &OrganizationMembership) -> laravel::Result<Vec<Property>> {
    crate::http::handlers::properties::accessible(membership)
        .await?
        .order_by(Property::reference)
        .get()
        .await
}

async fn community_members(
    membership: &OrganizationMembership,
    community_id: u64,
) -> laravel::Result<Vec<OrganizationMembership>> {
    let ids: Vec<_> = CommunityAssignment::query()
        .filter(CommunityAssignment::organization_id.eq(membership.organization_id))
        .filter(CommunityAssignment::community_id.eq(community_id))
        .get()
        .await?
        .into_iter()
        .map(|assignment| assignment.organization_membership_id)
        .collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    OrganizationMembership::query()
        .filter(OrganizationMembership::organization_id.eq(membership.organization_id))
        .filter(OrganizationMembership::id.is_in(ids))
        .filter(OrganizationMembership::status.eq(MembershipStatus::Active))
        .has_where(OrganizationMembership::user, User::is_active.eq(true))
        .with(OrganizationMembership::user)
        .order_by(OrganizationMembership::id)
        .get()
        .await
}

async fn accessible_members(membership: &OrganizationMembership) -> laravel::Result<Vec<OrganizationMembership>> {
    let community_ids: Vec<_> = crate::http::handlers::communities::accessible(membership)
        .get()
        .await?
        .into_iter()
        .map(|community| community.id)
        .collect();
    if community_ids.is_empty() {
        return Ok(Vec::new());
    }
    let ids: std::collections::BTreeSet<_> = CommunityAssignment::query()
        .filter(CommunityAssignment::organization_id.eq(membership.organization_id))
        .filter(CommunityAssignment::community_id.is_in(community_ids))
        .get()
        .await?
        .into_iter()
        .map(|assignment| assignment.organization_membership_id)
        .collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    OrganizationMembership::query()
        .filter(OrganizationMembership::organization_id.eq(membership.organization_id))
        .filter(OrganizationMembership::id.is_in(ids.into_iter().collect::<Vec<_>>()))
        .filter(OrganizationMembership::status.eq(MembershipStatus::Active))
        .has_where(OrganizationMembership::user, User::is_active.eq(true))
        .with(OrganizationMembership::user)
        .order_by(OrganizationMembership::id)
        .get()
        .await
}

async fn activity(incident: &Incident, membership: &OrganizationMembership) -> laravel::Result<Vec<serde_json::Value>> {
    Ok(IncidentActivity::query()
        .filter(IncidentActivity::organization_id.eq(membership.organization_id))
        .filter(IncidentActivity::incident_id.eq(incident.id))
        .with(IncidentActivity::user)
        .order_by(IncidentActivity::created_at)
        .order_by(IncidentActivity::id)
        .get()
        .await?
        .iter()
        .map(|entry| {
            json!({
                "id": entry.id.to_string(),
                "type": entry.activity_type,
                "oldValue": entry.old_value,
                "newValue": entry.new_value,
                "body": entry.body,
                "userName": entry.user.name,
                "createdAt": entry.created_at,
            })
        })
        .collect())
}

pub async fn index(
    user: Authenticated<User>,
    session: Session,
    Query(filters): Query<Filters>,
) -> laravel::Result<Page> {
    let membership = active(&user, &session).await?;
    let base = accessible(&membership).await?;
    let counts = json!({
        "total": base.count().await?,
        "open": accessible(&membership).await?.filter(Incident::status.is_in([IncidentStatus::Open, IncidentStatus::InProgress, IncidentStatus::Pending])).count().await?,
        "resolved": accessible(&membership).await?.filter(Incident::status.eq(IncidentStatus::Resolved)).count().await?,
        "closed": accessible(&membership).await?.filter(Incident::status.eq(IncidentStatus::Closed)).count().await?,
    });
    let pending = Incident::status.is_in([
        IncidentStatus::Open,
        IncidentStatus::InProgress,
        IncidentStatus::Pending,
    ]);
    let follow_up = match filters.follow_up.as_deref() {
        Some("open") => Some(pending),
        Some("overdue") => {
            let today = laravel::now()
                .in_tz("Europe/Madrid")
                .map_err(|error| laravel::Error::msg(error.to_string()))?
                .date();
            Some(pending & Incident::due_date.lt(today))
        }
        Some("unassigned") => Some(pending & Incident::assigned_membership_id.is_null()),
        Some("mine") => Some(pending & Incident::assigned_membership_id.eq(membership.id)),
        _ => None,
    };
    let rows =
        accessible(&membership)
            .await?
            .filter(filters.q.as_deref().map(|q| {
                Incident::reference.contains(q) | Incident::title.contains(q) | Incident::description.contains(q)
            }))
            .filter(filters.community_id.map(|id| Incident::community_id.eq(id)))
            .filter(filters.property_id.map(|id| Incident::property_id.eq(id)))
            .filter(follow_up)
            .filter(filters.priority.map(|priority| Incident::priority.eq(priority)))
            .filter(filters.status.map(|status| Incident::status.eq(status)))
            .filter(filters.category.map(|category| Incident::category.eq(category)))
            .filter(
                filters
                    .assigned_membership_id
                    .map(|id| Incident::assigned_membership_id.eq(id)),
            )
            .with((Incident::community, Incident::property))
            .with(Incident::assignee.with(OrganizationMembership::user))
            .order_by(match filters.sort.as_deref() {
                Some("oldest") => Incident::reported_at.asc(),
                Some("priority") => Incident::priority.desc(),
                Some("due_date") => Incident::due_date.asc(),
                _ => Incident::reported_at.desc(),
            })
            .order_by(Incident::id.desc())
            .simple_paginate(25)
            .await?
            .with_query_string()
            .map(|incident| {
                json!({
                    "id": incident.id.to_string(),
                    "reference": incident.reference,
                    "title": incident.title,
                    "category": incident.category,
                    "priority": incident.priority,
                    "status": incident.status,
                    "reportedAt": incident.reported_at,
                    "dueDate": incident.due_date,
                    "community": incident.community.name,
                    "property": incident.property.as_ref().map(|property| property.reference.clone()),
                    "assignee": incident.assignee.as_ref().map(|membership| membership.user.name.clone()),
                })
            });
    let communities = active_communities(&membership).await?;
    let properties = active_properties(&membership).await?;
    let members = accessible_members(&membership).await?;
    let workspace = Workspace::load(&user, Some(&membership)).await?;
    Ok(inertia::render(
        "Incidents/Index",
        props! {
            incidents => rows,
            counts => counts,
            filters => json!({"q":filters.q,"community_id":filters.community_id,"property_id":filters.property_id,"priority":filters.priority,"status":filters.status,"category":filters.category,"assigned_membership_id":filters.assigned_membership_id,"sort":filters.sort,"follow_up":filters.follow_up}),
            communities => communities.iter().map(|row| json!({"id":row.id.to_string(),"name":row.name})).collect::<Vec<_>>(),
            properties => properties.iter().map(|row| json!({"id":row.id.to_string(),"communityId":row.community_id.to_string(),"reference":row.reference})).collect::<Vec<_>>(),
            members => members.iter().map(|row| json!({"id":row.id.to_string(),"name":row.user.name})).collect::<Vec<_>>(),
            canCreate => true,
            workspace => workspace,
        },
    ))
}

pub async fn create(
    user: Authenticated<User>,
    session: Session,
    Query(filters): Query<Filters>,
) -> laravel::Result<Page> {
    let membership = active(&user, &session).await?;
    let communities = active_communities(&membership).await?;
    let properties = active_properties(&membership).await?;
    let selected_property = filters
        .property_id
        .filter(|id| properties.iter().any(|property| property.id == *id));
    let selected_community = filters
        .community_id
        .filter(|id| communities.iter().any(|community| community.id == *id))
        .or_else(|| {
            selected_property.and_then(|id| {
                properties
                    .iter()
                    .find(|property| property.id == id)
                    .map(|p| p.community_id)
            })
        });
    let members = match selected_community {
        Some(community_id) => community_members(&membership, community_id).await?,
        None => Vec::new(),
    };
    Ok(inertia::render(
        "Incidents/Form",
        props! {
            incident => None::<Incident>,
            communities => communities.iter().map(|row| json!({"id":row.id.to_string(),"name":row.name})).collect::<Vec<_>>(),
            properties => properties.iter().map(|row| json!({"id":row.id.to_string(),"communityId":row.community_id.to_string(),"reference":row.reference})).collect::<Vec<_>>(),
            members => members.iter().map(|row| json!({"id":row.id.to_string(),"name":row.user.name})).collect::<Vec<_>>(),
            selectedCommunityId => selected_community.map(|id| id.to_string()),
            selectedPropertyId => selected_property.map(|id| id.to_string()),
            canAssign => can_manage(&membership, true),
            workspace => Workspace::load(&user, Some(&membership)).await?,
        },
    ))
}

pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(form): Valid<IncidentForm>,
) -> laravel::Result<Redirect> {
    let membership = active(&user, &session).await?;
    let community = community(&membership, form.community_id).await?;
    let assigned = CommunityAssignment::query()
        .filter(CommunityAssignment::community_id.eq(community.id))
        .filter(CommunityAssignment::organization_membership_id.eq(membership.id))
        .exists()
        .await?;
    if membership.role == MembershipRole::Employee && form.assigned_membership_id.is_some() {
        return Err(laravel::abort(403));
    }
    if let Some(property_id) = form.property_id
        && !Property::query()
            .filter(Property::id.eq(property_id))
            .filter(Property::organization_id.eq(membership.organization_id))
            .filter(Property::community_id.eq(community.id))
            .exists()
            .await?
    {
        invalid!(property_id => "Selecciona un inmueble de la comunidad indicada.");
    }
    if !can_create(&membership, assigned) {
        return Err(laravel::abort(404));
    }
    let id = incident_actions::create_incident(
        &user,
        &membership,
        &community,
        form.property_id,
        &form.title,
        &form.description,
        form.category,
        form.priority,
        form.due_date,
        form.assigned_membership_id,
    )
    .await?;
    Ok(redirect!(show, id).with("status", "Incidencia registrada."))
}

fn can_create(membership: &OrganizationMembership, assigned: bool) -> bool {
    matches!(membership.role, MembershipRole::Owner | MembershipRole::Admin) || assigned
}

pub async fn show(user: Authenticated<User>, session: Session, Params(id): Params<u64>) -> laravel::Result<Page> {
    let membership = active(&user, &session).await?;
    let incident = locate(&user, &membership, id, false).await?;
    let assigned = CommunityAssignment::query()
        .filter(CommunityAssignment::community_id.eq(incident.community_id))
        .filter(CommunityAssignment::organization_membership_id.eq(membership.id))
        .exists()
        .await?;
    let can_manage = can_manage(&membership, assigned);
    let members = if can_manage {
        community_members(&membership, incident.community_id).await?
    } else {
        Vec::new()
    };
    let activities = activity(&incident, &membership).await?;
    let documents = crate::http::handlers::documents::related_by_incident(&membership, incident.id).await?;
    Ok(inertia::render(
        "Incidents/Show",
        props! {
            incident => json!({
                "id":incident.id.to_string(),"reference":incident.reference,"title":incident.title,"description":incident.description,
                "category":incident.category,"priority":incident.priority,"status":incident.status,
                "reportedAt":incident.reported_at,"dueDate":incident.due_date,"resolvedAt":incident.resolved_at,"closedAt":incident.closed_at,
                "communityId":incident.community_id.to_string(),"communityName":incident.community.name,
                "propertyId":incident.property_id.map(|id|id.to_string()),"propertyReference":incident.property.as_ref().map(|property|property.reference.clone()),
                "reporter":incident.reporter.name,"assignedMembershipId":incident.assigned_membership_id.map(|id|id.to_string()),
                "assignee":incident.assignee.as_ref().map(|member|member.user.name.clone()),
            }),
            activities => activities,
            documents => documents,
            members => members.iter().map(|row| json!({"id":row.id.to_string(),"name":row.user.name})).collect::<Vec<_>>(),
            canManage => can_manage,
            canComment => true,
            workspace => Workspace::load(&user, Some(&membership)).await?,
        },
    ))
}

pub async fn edit(user: Authenticated<User>, session: Session, Params(id): Params<u64>) -> laravel::Result<Page> {
    let membership = active(&user, &session).await?;
    let incident = locate(&user, &membership, id, true).await?;
    Ok(inertia::render(
        "Incidents/Form",
        props! {
            incident => &incident,
            communities => json!([{"id":incident.community.id.to_string(),"name":incident.community.name}]),
            properties => incident.property.as_ref().map(|property| json!([{"id":property.id.to_string(),"communityId":property.community_id.to_string(),"reference":property.reference}])).unwrap_or_else(||json!([])),
            members => Vec::<serde_json::Value>::new(),
            selectedCommunityId => incident.community_id.to_string(),
            canAssign => false,
            workspace => Workspace::load(&user, Some(&membership)).await?,
        },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    session: Session,
    Params(id): Params<u64>,
    Valid(form): Valid<IncidentForm>,
) -> laravel::Result<Redirect> {
    let membership = active(&user, &session).await?;
    let incident = locate(&user, &membership, id, true).await?;
    if incident.community_id != form.community_id || incident.property_id != form.property_id {
        invalid!(community_id => "La comunidad y el inmueble no se pueden cambiar tras registrar la incidencia.");
    }
    if form.assigned_membership_id.is_some() {
        invalid!(assigned_membership_id => "Cambia el responsable desde la ficha de la incidencia.");
    }
    incident_actions::update_details(
        incident.id,
        &membership,
        &user,
        &form.title,
        &form.description,
        form.category,
        form.priority,
        form.due_date,
    )
    .await?;
    Ok(redirect!(show, id).with("status", "Incidencia actualizada."))
}

pub async fn status(
    user: Authenticated<User>,
    session: Session,
    Params(id): Params<u64>,
    Valid(form): Valid<StatusForm>,
) -> laravel::Result<Redirect> {
    let membership = active(&user, &session).await?;
    locate(&user, &membership, id, true).await?;
    incident_actions::change_status(id, &membership, &user, form.status).await?;
    Ok(redirect!(show, id).with("status", "Estado de la incidencia actualizado."))
}

pub async fn assignment(
    user: Authenticated<User>,
    session: Session,
    Params(id): Params<u64>,
    Valid(form): Valid<AssignmentForm>,
) -> laravel::Result<Redirect> {
    let membership = active(&user, &session).await?;
    locate(&user, &membership, id, true).await?;
    let changed = incident_actions::assign(id, &membership, &user, form.assigned_membership_id).await?;
    Ok(redirect!(show, id).with(
        "status",
        if changed {
            "Responsable actualizado."
        } else {
            "El responsable no ha cambiado."
        },
    ))
}

pub async fn comments(
    user: Authenticated<User>,
    session: Session,
    Params(id): Params<u64>,
    Valid(form): Valid<CommentForm>,
) -> laravel::Result<Redirect> {
    let membership = active(&user, &session).await?;
    let incident = locate(&user, &membership, id, false).await?;
    create_comment(&incident, &user, &membership, &form.body).await?;
    Ok(redirect!(show, id).with("status", "Comentario añadido."))
}

async fn create_comment(
    incident: &Incident,
    user: &User,
    membership: &OrganizationMembership,
    body: &str,
) -> laravel::Result<()> {
    incident_actions::comment(incident, user, membership, body).await
}

pub async fn members_for_community(
    membership: &OrganizationMembership,
    community_id: u64,
) -> laravel::Result<Vec<OrganizationMembership>> {
    community_members(membership, community_id).await
}
