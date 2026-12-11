use crate::http::{active_organization, workspace::Workspace};
use crate::models::{
    Community, CommunityAssignment, MembershipRole, OrganizationMembership, Property, PropertyOwnership,
    PropertyPolicy, PropertyStatus, PropertyType, User,
};
use laravel::auth::Authenticated;
use laravel::db::Builder;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde_json::json;

#[laravel::query]
pub struct Filters {
    q: Option<String>,
    community_id: Option<u64>,
    status: Option<PropertyStatus>,
    property_type: Option<PropertyType>,
    ownership: Option<String>,
    sort: Option<String>,
}
#[laravel::input]
#[validate(authenticated)]
pub struct PropertyForm {
    community_id: u64,
    #[validate(required, max_length(80))]
    reference: String,
    property_type: PropertyType,
    name: Option<String>,
    block: Option<String>,
    staircase: Option<String>,
    floor: Option<String>,
    door: Option<String>,
    #[validate(max_length(32))]
    cadastral_reference: Option<String>,
    #[validate(min_value(0))]
    built_area: Option<Decimal>,
    #[validate(min_value(0))]
    usable_area: Option<Decimal>,
    #[validate(min_value(0), max_value(100))]
    participation_coefficient: Option<Decimal>,
    notes: Option<String>,
}
pub async fn accessible(m: &OrganizationMembership) -> laravel::Result<Builder<Property>> {
    let q = Property::query().filter(Property::organization_id.eq(m.organization_id));
    if matches!(m.role, MembershipRole::Owner | MembershipRole::Admin) {
        Ok(q)
    } else {
        let ids: Vec<u64> = Community::query()
            .filter(Community::organization_id.eq(m.organization_id))
            .has_where(
                Community::assignments,
                CommunityAssignment::organization_membership_id.eq(m.id),
            )
            .get()
            .await?
            .iter()
            .map(|c| c.id)
            .collect();
        Ok(q.filter(Property::community_id.is_in(ids)))
    }
}
async fn active(u: &User, s: &Session) -> laravel::Result<OrganizationMembership> {
    active_organization::resolve(u, s).await?.or_abort(404)
}
async fn locate(u: &User, m: &OrganizationMembership, id: u64, edit: bool) -> laravel::Result<Property> {
    let p = accessible(m)
        .await?
        .filter(Property::id.eq(super::supported_id(id)?))
        .with(Property::community)
        .first()
        .await?
        .or_abort(404)?;
    let assigned = p
        .community()
        .has_where(
            Community::assignments,
            CommunityAssignment::organization_membership_id.eq(m.id),
        )
        .exists()
        .await?;
    if edit {
        u.authorize(PropertyPolicy::update, (&p, m, &assigned)).await?
    } else {
        u.authorize(PropertyPolicy::view, (&p, m, &assigned)).await?
    }
    Ok(p)
}
pub async fn index(user: Authenticated<User>, session: Session, Query(f): Query<Filters>) -> laravel::Result<Page> {
    let m = active(&user, &session).await?;
    let counts = json!({"total":accessible(&m).await?.count().await?,"active":accessible(&m).await?.filter(Property::status.eq(PropertyStatus::Active)).count().await?,"inactive":accessible(&m).await?.filter(Property::status.eq(PropertyStatus::Inactive)).count().await?,"archived":accessible(&m).await?.filter(Property::status.eq(PropertyStatus::Archived)).count().await?});
    let incomplete = if f.ownership.as_deref() == Some("incomplete") {
        let today = laravel::time::today();
        let complete_ownership = PropertyOwnership::query()
            .filter(PropertyOwnership::organization_id.eq(m.organization_id))
            .filter(PropertyOwnership::start_date.le(today))
            .filter(PropertyOwnership::end_date.is_null() | PropertyOwnership::end_date.gt(today))
            .select_column(PropertyOwnership::property_id)
            .group_by([PropertyOwnership::property_id])
            .having(PropertyOwnership::ownership_percentage.sum().ge(100));
        Some(Property::status.eq(PropertyStatus::Active) & Property::id.is_not_in(complete_ownership))
    } else {
        None
    };
    let rows = accessible(&m)
        .await?
        .filter(f.q.as_deref().map(|q| {
            Property::reference.contains(q) | Property::name.contains(q) | Property::cadastral_reference.contains(q)
        }))
        .filter(f.community_id.map(|id| Property::community_id.eq(id)))
        .filter(incomplete)
        .filter(f.status.map(|s| Property::status.eq(s)))
        .filter(f.property_type.map(|t| Property::property_type.eq(t)))
        .with(Property::community)
        .order_by(match f.sort.as_deref() {
            Some("newest") => Property::created_at.desc(),
            Some("reference_desc") => Property::reference.desc(),
            _ => Property::reference.asc(),
        })
        .order_by(Property::id)
        .simple_paginate(25)
        .await?
        .with_query_string();
    Ok(inertia::render(
        "Properties/Index",
        props! {properties=>rows,counts=>counts,filters=>json!({"q":f.q,"community_id":f.community_id,"status":f.status,"property_type":f.property_type,"sort":f.sort,"ownership":f.ownership}),canManage=>user.can(PropertyPolicy::manage,&m).await?,workspace=>Workspace::load(&user,Some(&m)).await?},
    ))
}
pub async fn create(
    user: Authenticated<User>,
    session: Session,
    Query(filters): Query<Filters>,
) -> laravel::Result<Page> {
    let m = active(&user, &session).await?;
    let communities = accessible_communities(&m).await?;
    Ok(inertia::render(
        "Properties/Form",
        props! {property=>None::<Property>,communities=>communities,selectedCommunityId=>filters.community_id,workspace=>Workspace::load(&user,Some(&m)).await?},
    ))
}
async fn accessible_communities(m: &OrganizationMembership) -> laravel::Result<Vec<Community>> {
    let q = Community::query().filter(Community::organization_id.eq(m.organization_id));
    Ok(if matches!(m.role, MembershipRole::Owner | MembershipRole::Admin) {
        q.get().await?
    } else {
        q.has_where(
            Community::assignments,
            CommunityAssignment::organization_membership_id.eq(m.id),
        )
        .get()
        .await?
    })
}
pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(f): Valid<PropertyForm>,
) -> laravel::Result<Redirect> {
    let m = active(&user, &session).await?;
    user.authorize(PropertyPolicy::manage, &m).await?;
    let c = community_for(&m, f.community_id).await?;
    let id = c.id;
    let result = create!(Property {
        organization_id: m.organization_id,
        community_id: id,
        reference: &f.reference,
        property_type: f.property_type,
        name: &f.name,
        block: &f.block,
        staircase: &f.staircase,
        floor: &f.floor,
        door: &f.door,
        cadastral_reference: &f.cadastral_reference,
        built_area: &f.built_area,
        usable_area: &f.usable_area,
        participation_coefficient: &f.participation_coefficient,
        notes: &f.notes,
        status: PropertyStatus::Active
    })
    .await;
    if result.as_ref().is_err_and(laravel::db::is_unique_violation) {
        laravel::validation::invalid!(reference=>"Ya existe esa referencia en la comunidad.");
    }
    let p = result?;
    Ok(redirect!(show, p.id).with("status", "Inmueble creado."))
}

async fn community_for(m: &OrganizationMembership, id: u64) -> laravel::Result<Community> {
    accessible_communities(m)
        .await?
        .into_iter()
        .find(|c| c.id == id)
        .or_abort(404)
}
pub async fn show(user: Authenticated<User>, session: Session, Params(id): Params<u64>) -> laravel::Result<Page> {
    let m = active(&user, &session).await?;
    let p = locate(&user, &m, id, false).await?;
    let rows = PropertyOwnership::query()
        .filter(PropertyOwnership::organization_id.eq(m.organization_id))
        .filter(PropertyOwnership::property_id.eq(p.id))
        .order_by(PropertyOwnership::start_date.desc())
        .get()
        .await?;
    let today = laravel::time::today();
    let ownership_total = crate::http::handlers::property_ownerships::current_total(&rows, today);
    let outstanding = Decimal::from(100) - &ownership_total;
    let owner_ids: Vec<_> = rows.iter().map(|row| row.owner_id).collect();
    let related_owners = crate::models::Owner::query()
        .filter(crate::models::Owner::organization_id.eq(m.organization_id))
        .filter(crate::models::Owner::id.is_in(owner_ids))
        .get()
        .await?;
    let ownership_rows: Vec<_> = rows
        .iter()
        .filter_map(|row| {
            let owner = related_owners.iter().find(|owner| owner.id == row.owner_id)?;
            let owner_name = if owner.owner_type == crate::models::OwnerType::Company {
                owner.company_name.clone().unwrap_or_default()
            } else {
                format!(
                    "{} {}",
                    owner.first_name.as_deref().unwrap_or(""),
                    owner.last_name.as_deref().unwrap_or("")
                )
            };
            Some(json!({
                "id": row.id.to_string(),
                "ownerId": owner.id.to_string(),
                "ownerName": owner_name,
                "ownershipPercentage": row.ownership_percentage,
                "startDate": row.start_date.to_string(),
                "endDate": row.end_date.map(|date| date.to_string()),
                "primaryContact": row.is_primary_contact,
                "current": crate::http::handlers::property_ownerships::is_current(row, today),
                "future": crate::http::handlers::property_ownerships::is_future(row, today),
            }))
        })
        .collect();
    let assigned = p
        .community()
        .has_where(
            Community::assignments,
            CommunityAssignment::organization_membership_id.eq(m.id),
        )
        .exists()
        .await?;
    let can_manage_ownerships = matches!(m.role, MembershipRole::Owner | MembershipRole::Admin)
        || (m.role == MembershipRole::Manager && assigned);
    let owners = crate::http::handlers::property_ownerships::owners_for(&m).await?;
    let incidents = crate::models::Incident::query()
        .filter(crate::models::Incident::organization_id.eq(m.organization_id))
        .filter(crate::models::Incident::community_id.eq(p.community_id))
        .filter(crate::models::Incident::property_id.eq(p.id))
        .order_by(crate::models::Incident::reported_at.desc())
        .simple_paginate(10)
        .await?
        .with_query_string();
    let documents = crate::http::handlers::documents::related_by_property(&m, p.id).await?;
    Ok(inertia::render(
        "Properties/Show",
        props! {
            property => &p,
            canManage => user.can(PropertyPolicy::manage, &m).await?,
            canEdit => { let a = true; user.can(PropertyPolicy::update, (&p, &m, &a)).await? },
            ownerships => ownership_rows,
            ownershipTotal => ownership_total,
            outstanding => outstanding,
            canManageOwnerships => can_manage_ownerships,
            owners => owners.iter().map(crate::http::handlers::property_ownerships::owner_option).collect::<Vec<_>>(),
            today => today.to_string(),
            incidents => incidents,
            documents => documents,
            workspace => Workspace::load(&user, Some(&m)).await?,
        },
    ))
}
pub async fn edit(user: Authenticated<User>, session: Session, Params(id): Params<u64>) -> laravel::Result<Page> {
    let m = active(&user, &session).await?;
    let p = locate(&user, &m, id, true).await?;
    let communities = accessible_communities(&m).await?;
    Ok(inertia::render(
        "Properties/Form",
        props! {property=>p,communities=>communities,selectedCommunityId=>None::<u64>,workspace=>Workspace::load(&user,Some(&m)).await?},
    ))
}
pub async fn update(
    user: Authenticated<User>,
    session: Session,
    Params(id): Params<u64>,
    Valid(f): Valid<PropertyForm>,
) -> laravel::Result<Redirect> {
    let m = active(&user, &session).await?;
    let mut p = locate(&user, &m, id, true).await?;
    let c = community_for(&m, f.community_id).await?;
    update!(p {
        community_id: c.id,
        reference: &f.reference,
        property_type: f.property_type,
        name: &f.name,
        block: &f.block,
        staircase: &f.staircase,
        floor: &f.floor,
        door: &f.door,
        cadastral_reference: &f.cadastral_reference,
        built_area: &f.built_area,
        usable_area: &f.usable_area,
        participation_coefficient: &f.participation_coefficient,
        notes: &f.notes
    })
    .await?;
    Ok(redirect!(show, id).with("status", "Inmueble actualizado."))
}
#[laravel::input]
#[validate(authenticated)]
pub struct StatusForm {
    status: PropertyStatus,
}
pub async fn status(
    user: Authenticated<User>,
    session: Session,
    Params(id): Params<u64>,
    Valid(f): Valid<StatusForm>,
) -> laravel::Result<Redirect> {
    let m = active(&user, &session).await?;
    user.authorize(PropertyPolicy::manage, &m).await?;
    let mut p = locate(&user, &m, id, true).await?;
    update!(p { status: f.status }).await?;
    Ok(redirect!(show, id).with("status", "Estado actualizado."))
}
