use laravel::auth::Authenticated;
use laravel::db::Builder;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde_json::json;

use crate::http::{active_organization, workspace::Workspace};
use crate::models::{
    Community, CommunityAssignment, CommunityPolicy, CommunityStatus, MembershipRole, MembershipStatus,
    OrganizationMembership, Property, PropertyStatus, User,
};

#[laravel::query]
pub struct Filters {
    q: Option<String>,
    city: Option<String>,
    status: Option<CommunityStatus>,
    sort: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CommunityForm {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, max_length(80))]
    code: String,
    #[transform(uppercase)]
    #[validate(max_length(16))]
    tax_id: Option<String>,
    #[validate(required, max_length(255))]
    address: String,
    #[validate(required, max_length(16))]
    postal_code: String,
    #[validate(required, max_length(255))]
    city: String,
    #[validate(required, max_length(255))]
    province: String,
    #[validate(required, max_length(255))]
    country: String,
    #[validate(email, max_length(255))]
    email: Option<String>,
    #[validate(max_length(32))]
    phone: Option<String>,
    management_start_date: Option<Date>,
    management_end_date: Option<Date>,
    notes: Option<String>,
}

impl CommunityForm {
    fn check(&self) -> laravel::Result<()> {
        if self
            .management_start_date
            .zip(self.management_end_date)
            .is_some_and(|(start, end)| end < start)
        {
            invalid!(management_end_date => "La fecha de finalización debe ser posterior al inicio.");
        }
        if let Some(nif) = &self.tax_id {
            let bytes = nif.as_bytes();
            if bytes.len() != 9 || bytes[0] != b'H' || !bytes[1..8].iter().all(u8::is_ascii_digit) {
                invalid!(tax_id => "Introduce un NIF válido de comunidad de propietarios.");
            }
            let sum: u32 = bytes[1..8]
                .iter()
                .enumerate()
                .map(|(i, b)| {
                    let n = u32::from(*b - b'0');
                    if i % 2 == 0 {
                        let d = n * 2;
                        d / 10 + d % 10
                    } else {
                        n
                    }
                })
                .sum();
            let digit = (10 - sum % 10) % 10;
            if bytes[8] != b'0' + digit as u8 && bytes[8] != b"JABCDEFGHI"[digit as usize] {
                invalid!(tax_id => "Introduce un NIF válido de comunidad de propietarios.");
            }
        }
        Ok(())
    }
}

pub fn accessible(membership: &OrganizationMembership) -> Builder<Community> {
    let query = Community::query().filter(Community::organization_id.eq(membership.organization_id));
    if matches!(membership.role, MembershipRole::Owner | MembershipRole::Admin) {
        query
    } else {
        query.has_where(
            Community::assignments,
            CommunityAssignment::organization_membership_id.eq(membership.id),
        )
    }
}

async fn active(user: &User, session: &Session) -> laravel::Result<OrganizationMembership> {
    active_organization::resolve(user, session).await?.or_abort(404)
}

async fn find(user: &User, membership: &OrganizationMembership, id: u64, editing: bool) -> laravel::Result<Community> {
    let community = accessible(membership)
        .filter(Community::id.eq(super::supported_id(id)?))
        .first()
        .await?
        .or_abort(404)?;
    let assigned = community
        .assignments()
        .filter(CommunityAssignment::organization_membership_id.eq(membership.id))
        .exists()
        .await?;
    if editing {
        user.authorize(CommunityPolicy::update, (&community, membership, &assigned))
            .await?;
    } else {
        user.authorize(CommunityPolicy::view, (&community, membership, &assigned))
            .await?;
    }
    Ok(community)
}

pub async fn index(
    user: Authenticated<User>,
    session: Session,
    Query(filters): Query<Filters>,
) -> laravel::Result<Page> {
    let membership = active(&user, &session).await?;
    let counts = json!({
        "total": accessible(&membership).count().await?,
        "active": accessible(&membership).filter(Community::status.eq(CommunityStatus::Active)).count().await?,
        "inactive": accessible(&membership).filter(Community::status.eq(CommunityStatus::Inactive)).count().await?,
        "archived": accessible(&membership).filter(Community::status.eq(CommunityStatus::Archived)).count().await?,
    });
    let communities = accessible(&membership)
        .filter(filters.q.as_deref().map(|q| {
            Community::name.contains(q)
                | Community::code.contains(q)
                | Community::tax_id.contains(q)
                | Community::address.contains(q)
        }))
        .filter(filters.city.as_deref().map(|city| Community::city.contains(city)))
        .filter(filters.status.map(|status| Community::status.eq(status)))
        .order_by(match filters.sort.as_deref() {
            Some("name_desc") => Community::name.desc(),
            Some("newest") => Community::created_at.desc(),
            _ => Community::name.asc(),
        })
        .order_by(Community::id)
        .simple_paginate(25)
        .await?
        .with_query_string();
    Ok(inertia::render(
        "Communities/Index",
        props! {
            communities => communities, counts => counts,
            filters => json!({"q":filters.q, "city":filters.city, "status":filters.status, "sort":filters.sort}),
            canManage => user.can(CommunityPolicy::manage, &membership).await?,
            workspace => Workspace::load(&user, Some(&membership)).await?,
        },
    ))
}

pub async fn create(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let membership = active(&user, &session).await?;
    user.authorize(CommunityPolicy::manage, &membership).await?;
    Ok(inertia::render(
        "Communities/Form",
        props! { community => None::<Community>, workspace => Workspace::load(&user, Some(&membership)).await? },
    ))
}

pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(form): Valid<CommunityForm>,
) -> laravel::Result<Redirect> {
    let membership = active(&user, &session).await?;
    user.authorize(CommunityPolicy::manage, &membership).await?;
    form.check()?;
    let result = create!(Community {
        organization_id: membership.organization_id,
        name: &form.name,
        code: &form.code,
        tax_id: &form.tax_id,
        address: &form.address,
        postal_code: &form.postal_code,
        city: &form.city,
        province: &form.province,
        country: &form.country,
        email: &form.email,
        phone: &form.phone,
        management_start_date: form.management_start_date,
        management_end_date: form.management_end_date,
        notes: &form.notes,
        status: CommunityStatus::Active,
    })
    .await;
    if result.as_ref().is_err_and(laravel::db::is_unique_violation) {
        invalid!(code => "Ya existe una comunidad con esa referencia.");
    }
    let community = result?;
    Ok(redirect!(show, community.id).with("status", "Comunidad creada."))
}

pub async fn show(user: Authenticated<User>, session: Session, Params(id): Params<u64>) -> laravel::Result<Page> {
    let membership = active(&user, &session).await?;
    let community = find(&user, &membership, id, false).await?;
    let assigned = community
        .assignments()
        .filter(CommunityAssignment::organization_membership_id.eq(membership.id))
        .exists()
        .await?;
    let can_manage = user.can(CommunityPolicy::manage, &membership).await?;
    let members = OrganizationMembership::query()
        .filter(OrganizationMembership::organization_id.eq(membership.organization_id))
        .filter(OrganizationMembership::status.eq(MembershipStatus::Active))
        .has_where(OrganizationMembership::user, User::is_active.eq(true))
        .with(OrganizationMembership::user)
        .order_by(OrganizationMembership::id)
        .get()
        .await?;
    let assigned_ids: Vec<u64> = community
        .assignments()
        .get()
        .await?
        .iter()
        .map(|assignment| assignment.organization_membership_id)
        .collect();
    let properties = Property::query()
        .filter(Property::organization_id.eq(membership.organization_id))
        .filter(Property::community_id.eq(community.id))
        .order_by(Property::reference)
        .simple_paginate(10)
        .await?
        .with_query_string();
    let property_counts = json!({
        "total": Property::query().filter(Property::organization_id.eq(membership.organization_id)).filter(Property::community_id.eq(community.id)).count().await?,
        "active": Property::query().filter(Property::organization_id.eq(membership.organization_id)).filter(Property::community_id.eq(community.id)).filter(Property::status.eq(PropertyStatus::Active)).count().await?,
        "inactive": Property::query().filter(Property::organization_id.eq(membership.organization_id)).filter(Property::community_id.eq(community.id)).filter(Property::status.eq(PropertyStatus::Inactive)).count().await?,
        "archived": Property::query().filter(Property::organization_id.eq(membership.organization_id)).filter(Property::community_id.eq(community.id)).filter(Property::status.eq(PropertyStatus::Archived)).count().await?,
    });
    let incidents = crate::models::Incident::query()
        .filter(crate::models::Incident::organization_id.eq(membership.organization_id))
        .filter(crate::models::Incident::community_id.eq(community.id))
        .order_by(crate::models::Incident::reported_at.desc())
        .simple_paginate(10)
        .await?
        .with_query_string();
    let incident_counts = json!({
        "total": crate::models::Incident::query().filter(crate::models::Incident::organization_id.eq(membership.organization_id)).filter(crate::models::Incident::community_id.eq(community.id)).count().await?,
        "open": crate::models::Incident::query().filter(crate::models::Incident::organization_id.eq(membership.organization_id)).filter(crate::models::Incident::community_id.eq(community.id)).filter(crate::models::Incident::status.is_in([crate::models::IncidentStatus::Open, crate::models::IncidentStatus::InProgress, crate::models::IncidentStatus::Pending])).count().await?,
    });
    let documents = crate::http::handlers::documents::related_by_community(&membership, community.id).await?;
    let community_properties = Property::query()
        .filter(Property::organization_id.eq(membership.organization_id))
        .filter(Property::community_id.eq(community.id))
        .order_by(Property::reference)
        .get()
        .await?;
    let property_ids: Vec<_> = community_properties.iter().map(|property| property.id).collect();
    let ownership_rows = if property_ids.is_empty() {
        Vec::new()
    } else {
        crate::models::PropertyOwnership::query()
            .filter(crate::models::PropertyOwnership::organization_id.eq(membership.organization_id))
            .filter(crate::models::PropertyOwnership::property_id.is_in(property_ids.clone()))
            .order_by(crate::models::PropertyOwnership::start_date.desc())
            .get()
            .await?
    };
    let owner_ids: Vec<_> = ownership_rows.iter().map(|row| row.owner_id).collect();
    let owners = crate::models::Owner::query()
        .filter(crate::models::Owner::organization_id.eq(membership.organization_id))
        .filter(crate::models::Owner::id.is_in(owner_ids))
        .order_by(crate::models::Owner::id)
        .get()
        .await?;
    let today = laravel::time::today();
    let community_owners: Vec<_> = owners
        .iter()
        .map(|owner| {
            let mut seen_properties = std::collections::BTreeSet::new();
            let properties: Vec<_> = ownership_rows
                .iter()
                .filter(|row| row.owner_id == owner.id && seen_properties.insert(row.property_id))
                .filter_map(|row| {
                    let property = community_properties.iter().find(|property| property.id == row.property_id)?;
                    Some(json!({
                        "id": property.id.to_string(),
                        "name": property.name,
                        "reference": property.reference,
                        "ownershipPercentage": row.ownership_percentage,
                        "current": crate::http::handlers::property_ownerships::is_current(row, today),
                    }))
                })
                .collect();
            json!({
                "id": owner.id.to_string(),
                "name": if owner.owner_type == crate::models::OwnerType::Company {
                    owner.company_name.clone().unwrap_or_default()
                } else {
                    format!("{} {}", owner.first_name.as_deref().unwrap_or(""), owner.last_name.as_deref().unwrap_or(""))
                },
                "properties": properties,
            })
        })
        .collect();
    let members: Vec<_> = members
        .iter()
        .filter(|member| can_manage || assigned_ids.contains(&member.id))
        .map(|member| {
            json!({
                "id": member.id.to_string(), "name": member.user.name,
                "assigned": assigned_ids.contains(&member.id)
            })
        })
        .collect();
    Ok(inertia::render(
        "Communities/Show",
        props! {
            community => &community,
            canManage => can_manage,
            members => members,
            properties => properties,
            propertyCounts => property_counts,
            communityOwners => community_owners,
            incidents => incidents,
            incidentCounts => incident_counts,
            documents => documents,
            canCreateIncident => true,
            canEdit => user.can(CommunityPolicy::update, (&community, &membership, &assigned)).await?,
            workspace => Workspace::load(&user, Some(&membership)).await?,
        },
    ))
}

pub async fn edit(user: Authenticated<User>, session: Session, Params(id): Params<u64>) -> laravel::Result<Page> {
    let membership = active(&user, &session).await?;
    let community = find(&user, &membership, id, true).await?;
    Ok(inertia::render(
        "Communities/Form",
        props! { community => community, workspace => Workspace::load(&user, Some(&membership)).await? },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    session: Session,
    Params(id): Params<u64>,
    Valid(form): Valid<CommunityForm>,
) -> laravel::Result<Redirect> {
    let membership = active(&user, &session).await?;
    let mut community = find(&user, &membership, id, true).await?;
    form.check()?;
    let result = update!(community {
        name: &form.name,
        code: &form.code,
        tax_id: &form.tax_id,
        address: &form.address,
        postal_code: &form.postal_code,
        city: &form.city,
        province: &form.province,
        country: &form.country,
        email: &form.email,
        phone: &form.phone,
        management_start_date: form.management_start_date,
        management_end_date: form.management_end_date,
        notes: &form.notes,
    })
    .await;
    if result.as_ref().is_err_and(laravel::db::is_unique_violation) {
        invalid!(code => "Ya existe una comunidad con esa referencia.");
    }
    result?;
    Ok(redirect!(show, id).with("status", "Comunidad actualizada."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct StatusForm {
    status: CommunityStatus,
}

pub async fn status(
    user: Authenticated<User>,
    session: Session,
    Params(id): Params<u64>,
    Valid(form): Valid<StatusForm>,
) -> laravel::Result<Redirect> {
    let membership = active(&user, &session).await?;
    user.authorize(CommunityPolicy::manage, &membership).await?;
    let mut community = find(&user, &membership, id, true).await?;
    update!(community { status: form.status }).await?;
    Ok(redirect!(show, id).with("status", "Estado actualizado."))
}

pub async fn assign(
    user: Authenticated<User>,
    session: Session,
    Params((id, member_id)): Params<(u64, u64)>,
) -> laravel::Result<Redirect> {
    let membership = active(&user, &session).await?;
    user.authorize(CommunityPolicy::manage, &membership).await?;
    find(&user, &membership, id, true).await?;
    laravel::db::transaction(async |_| {
        crate::actions::administration::lock().await?;
        let organization =
            crate::actions::organization_memberships::locked_organization(membership.organization_id).await?;
        let (actor, active) = crate::actions::organization_memberships::active_actor(user.id, &organization).await?;
        actor.authorize(CommunityPolicy::manage, &active).await?;
        let target = OrganizationMembership::query()
            .filter(
                OrganizationMembership::organization_id.eq(organization.id)
                    & OrganizationMembership::id.eq(super::supported_id(member_id)?)
                    & OrganizationMembership::status.eq(MembershipStatus::Active),
            )
            .has_where(OrganizationMembership::user, User::is_active.eq(true))
            .first()
            .await?
            .or_abort(404)?;
        if !CommunityAssignment::query()
            .filter(
                CommunityAssignment::community_id.eq(id)
                    & CommunityAssignment::organization_membership_id.eq(target.id),
            )
            .exists()
            .await?
        {
            create!(CommunityAssignment {
                organization_id: organization.id,
                community_id: id,
                organization_membership_id: target.id
            })
            .await?;
        }
        Ok(())
    })
    .await?;
    Ok(redirect!(show, id).with("status", "Trabajador asignado."))
}

pub async fn unassign(
    user: Authenticated<User>,
    session: Session,
    Params((id, member_id)): Params<(u64, u64)>,
) -> laravel::Result<Redirect> {
    let membership = active(&user, &session).await?;
    user.authorize(CommunityPolicy::manage, &membership).await?;
    let community = find(&user, &membership, id, true).await?;
    community
        .assignments()
        .filter(CommunityAssignment::organization_membership_id.eq(super::supported_id(member_id)?))
        .delete()
        .await?;
    Ok(redirect!(show, id).with("status", "Asignación retirada."))
}
