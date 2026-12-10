use crate::actions::property_ownerships as ownership_actions;
use crate::http::{active_organization, workspace::Workspace};
use crate::models::{
    Community, CommunityAssignment, MembershipRole, OrganizationMembership, Owner, OwnerStatus, Property,
    PropertyOwnership, PropertyPolicy, User,
};
use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde_json::json;

#[laravel::input]
#[validate(authenticated)]
pub struct OwnershipForm {
    owner_id: u64,
    #[validate(min_value(0.00001), max_value(100))]
    ownership_percentage: Decimal,
    start_date: Date,
    end_date: Option<Date>,
    is_primary_contact: Option<bool>,
    notes: Option<String>,
}

impl OwnershipForm {
    fn values(&self) -> ownership_actions::Values {
        ownership_actions::Values {
            owner_id: self.owner_id,
            ownership_percentage: self.ownership_percentage.clone(),
            start_date: self.start_date,
            end_date: self.end_date,
            is_primary_contact: self.is_primary_contact.unwrap_or(false),
            notes: self.notes.clone(),
        }
    }
}

async fn membership(user: &User, session: &Session) -> laravel::Result<OrganizationMembership> {
    active_organization::resolve(user, session).await?.or_abort(404)
}

async fn property(user: &User, membership: &OrganizationMembership, id: u64) -> laravel::Result<(Property, bool)> {
    let property = crate::http::handlers::properties::accessible(membership)
        .await?
        .filter(Property::id.eq(crate::http::handlers::supported_id(id)?))
        .with(Property::community)
        .first()
        .await?
        .or_abort(404)?;
    let assigned = property
        .community()
        .has_where(
            Community::assignments,
            CommunityAssignment::organization_membership_id.eq(membership.id),
        )
        .exists()
        .await?;
    user.authorize(PropertyPolicy::view, (&property, membership, &assigned))
        .await?;
    Ok((property, assigned))
}

fn can_manage(membership: &OrganizationMembership, assigned: bool) -> bool {
    matches!(membership.role, MembershipRole::Owner | MembershipRole::Admin)
        || (membership.role == MembershipRole::Manager && assigned)
}

pub async fn owners_for(membership: &OrganizationMembership) -> laravel::Result<Vec<Owner>> {
    let query = Owner::query()
        .filter(Owner::organization_id.eq(membership.organization_id))
        .filter(Owner::status.eq(OwnerStatus::Active));
    if matches!(membership.role, MembershipRole::Owner | MembershipRole::Admin) {
        return query.order_by(Owner::id).get().await;
    }

    let properties = crate::http::handlers::properties::accessible(membership)
        .await?
        .get()
        .await?;
    let property_ids: Vec<_> = properties.iter().map(|property| property.id).collect();
    if property_ids.is_empty() {
        return Ok(Vec::new());
    }
    let ownerships = PropertyOwnership::query()
        .filter(PropertyOwnership::organization_id.eq(membership.organization_id))
        .filter(PropertyOwnership::property_id.is_in(property_ids))
        .get()
        .await?;
    let mut owner_ids: Vec<_> = ownerships.iter().map(|row| row.owner_id).collect();
    owner_ids.sort_unstable();
    owner_ids.dedup();
    query.filter(Owner::id.is_in(owner_ids)).order_by(Owner::id).get().await
}

pub async fn create(
    user: Authenticated<User>,
    session: Session,
    Params(property_id): Params<u64>,
) -> laravel::Result<Page> {
    let membership = membership(&user, &session).await?;
    let (property, assigned) = property(&user, &membership, property_id).await?;
    if !can_manage(&membership, assigned) {
        return Err(laravel::abort(403));
    }
    let owners = owners_for(&membership).await?;
    Ok(inertia::render(
        "Properties/OwnershipForm",
        props! {
            property => property,
            ownership => None::<PropertyOwnership>,
            owners => owners.iter().map(owner_option).collect::<Vec<_>>(),
            today => laravel::time::today().to_string(),
            workspace => Workspace::load(&user, Some(&membership)).await?,
        },
    ))
}

pub fn owner_option(owner: &Owner) -> serde_json::Value {
    json!({
        "id": owner.id.to_string(),
        "name": if owner.owner_type == crate::models::OwnerType::Company {
            owner.company_name.clone().unwrap_or_default()
        } else {
            format!("{} {}", owner.first_name.as_deref().unwrap_or(""), owner.last_name.as_deref().unwrap_or(""))
        }
    })
}

pub async fn edit(
    user: Authenticated<User>,
    session: Session,
    Params((property_id, ownership_id)): Params<(u64, u64)>,
) -> laravel::Result<Page> {
    let membership = membership(&user, &session).await?;
    let (property, assigned) = property(&user, &membership, property_id).await?;
    if !can_manage(&membership, assigned) {
        return Err(laravel::abort(403));
    }
    let ownership = PropertyOwnership::query()
        .filter(PropertyOwnership::organization_id.eq(membership.organization_id))
        .filter(PropertyOwnership::property_id.eq(property.id))
        .filter(PropertyOwnership::id.eq(crate::http::handlers::supported_id(ownership_id)?))
        .first()
        .await?
        .or_abort(404)?;
    let mut owners = owners_for(&membership).await?;
    if !owners.iter().any(|owner| owner.id == ownership.owner_id)
        && let Some(owner) = Owner::query()
            .filter(Owner::organization_id.eq(membership.organization_id))
            .filter(Owner::id.eq(ownership.owner_id))
            .first()
            .await?
    {
        owners.push(owner);
    }
    Ok(inertia::render(
        "Properties/OwnershipForm",
        props! {
            property => property,
            ownership => ownership,
            owners => owners.iter().map(owner_option).collect::<Vec<_>>(),
            today => laravel::time::today().to_string(),
            workspace => Workspace::load(&user, Some(&membership)).await?,
        },
    ))
}

pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Params(property_id): Params<u64>,
    Valid(form): Valid<OwnershipForm>,
) -> laravel::Result<Redirect> {
    let membership = membership(&user, &session).await?;
    let (property, assigned) = property(&user, &membership, property_id).await?;
    if !can_manage(&membership, assigned) {
        return Err(laravel::abort(403));
    }
    ownership_actions::store(membership.organization_id, property.id, form.values()).await?;
    Ok(redirect!(crate::http::handlers::properties::show, property.id).with("status", "Titularidad añadida."))
}

pub async fn update(
    user: Authenticated<User>,
    session: Session,
    Params((property_id, ownership_id)): Params<(u64, u64)>,
    Valid(form): Valid<OwnershipForm>,
) -> laravel::Result<Redirect> {
    let membership = membership(&user, &session).await?;
    let (property, assigned) = property(&user, &membership, property_id).await?;
    if !can_manage(&membership, assigned) {
        return Err(laravel::abort(403));
    }
    ownership_actions::update(
        membership.organization_id,
        property.id,
        crate::http::handlers::supported_id(ownership_id)?,
        form.values(),
    )
    .await?;
    Ok(redirect!(crate::http::handlers::properties::show, property.id).with("status", "Titularidad actualizada."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct FinishForm {
    end_date: Date,
}

pub async fn finish(
    user: Authenticated<User>,
    session: Session,
    Params((property_id, ownership_id)): Params<(u64, u64)>,
    Valid(form): Valid<FinishForm>,
) -> laravel::Result<Redirect> {
    let membership = membership(&user, &session).await?;
    let (property, assigned) = property(&user, &membership, property_id).await?;
    if !can_manage(&membership, assigned) {
        return Err(laravel::abort(403));
    }
    ownership_actions::finish(
        membership.organization_id,
        property.id,
        crate::http::handlers::supported_id(ownership_id)?,
        form.end_date,
    )
    .await?;
    Ok(redirect!(crate::http::handlers::properties::show, property.id).with("status", "Titularidad finalizada."))
}

pub async fn replace(
    user: Authenticated<User>,
    session: Session,
    Params(property_id): Params<u64>,
    Valid(form): Valid<OwnershipForm>,
) -> laravel::Result<Redirect> {
    let membership = membership(&user, &session).await?;
    let (property, assigned) = property(&user, &membership, property_id).await?;
    if !can_manage(&membership, assigned) {
        return Err(laravel::abort(403));
    }
    ownership_actions::replace_current(membership.organization_id, property.id, form.values()).await?;
    Ok(redirect!(crate::http::handlers::properties::show, property.id)
        .with("status", "Cambio de titularidad realizado."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct PrimaryForm {
    is_primary_contact: bool,
}

pub async fn primary(
    user: Authenticated<User>,
    session: Session,
    Params((property_id, ownership_id)): Params<(u64, u64)>,
    Valid(form): Valid<PrimaryForm>,
) -> laravel::Result<Redirect> {
    let membership = membership(&user, &session).await?;
    let (property, assigned) = property(&user, &membership, property_id).await?;
    if !can_manage(&membership, assigned) {
        return Err(laravel::abort(403));
    }
    ownership_actions::set_primary(
        membership.organization_id,
        property.id,
        crate::http::handlers::supported_id(ownership_id)?,
        form.is_primary_contact,
    )
    .await?;
    Ok(redirect!(crate::http::handlers::properties::show, property.id)
        .with("status", "Contacto principal actualizado."))
}

pub fn current_total(rows: &[PropertyOwnership], date: Date) -> Decimal {
    rows.iter()
        .filter(|row| row.start_date <= date && row.end_date.is_none_or(|end| date < end))
        .fold(Decimal::from(0), |total, row| total + &row.ownership_percentage)
}

pub fn is_current(row: &PropertyOwnership, date: Date) -> bool {
    row.start_date <= date && row.end_date.is_none_or(|end| date < end)
}

pub fn is_future(row: &PropertyOwnership, date: Date) -> bool {
    row.start_date > date
}

pub fn primary_today(row: &PropertyOwnership, date: Date) -> bool {
    row.is_primary_contact && is_current(row, date)
}
