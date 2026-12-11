use crate::http::{active_organization, workspace::Workspace};
use crate::models::{
    Community, MembershipRole, OrganizationMembership, Owner, OwnerPolicy, OwnerStatus, OwnerType, Property,
    PropertyOwnership, User,
};
use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

#[laravel::query]
pub struct Filters {
    q: Option<String>,
    status: Option<OwnerStatus>,
    owner_type: Option<OwnerType>,
    sort: Option<String>,
}
#[laravel::input]
#[validate(authenticated)]
pub struct OwnerForm {
    owner_type: OwnerType,
    first_name: Option<String>,
    last_name: Option<String>,
    company_name: Option<String>,
    tax_id: Option<String>,
    #[validate(email)]
    email: Option<String>,
    phone: Option<String>,
    address: Option<String>,
    postal_code: Option<String>,
    city: Option<String>,
    province: Option<String>,
    country: Option<String>,
    preferred_language: String,
    notes: Option<String>,
}
impl OwnerForm {
    fn individual_first_name(&self) -> Option<String> {
        (self.owner_type == OwnerType::Individual)
            .then(|| self.first_name.clone())
            .flatten()
    }
    fn individual_last_name(&self) -> Option<String> {
        (self.owner_type == OwnerType::Individual)
            .then(|| self.last_name.clone())
            .flatten()
    }
    fn company_name(&self) -> Option<String> {
        (self.owner_type == OwnerType::Company)
            .then(|| self.company_name.clone())
            .flatten()
    }
    fn validate_identity(&self) -> laravel::Result<()> {
        match self.owner_type {
            OwnerType::Individual => {
                if self.first_name.as_deref().is_none_or(|value| value.trim().is_empty()) {
                    invalid!(first_name=>"El nombre es obligatorio para una persona física.");
                }
                if self.last_name.as_deref().is_none_or(|value| value.trim().is_empty()) {
                    invalid!(last_name=>"Los apellidos son obligatorios para una persona física.");
                }
            }
            OwnerType::Company => {
                if self.company_name.as_deref().is_none_or(|value| value.trim().is_empty()) {
                    invalid!(company_name=>"La razón social es obligatoria para una persona jurídica.");
                }
            }
        }
        if self.preferred_language.len() > 10 {
            invalid!(preferred_language=>"El idioma preferido no puede superar 10 caracteres.");
        }
        Ok(())
    }
    fn normalized_tax_id(&self) -> Option<String> {
        self.tax_id
            .as_ref()
            .map(|value| {
                value
                    .chars()
                    .filter(|c| !c.is_whitespace() && *c != '-' && *c != '.')
                    .flat_map(char::to_uppercase)
                    .collect::<String>()
            })
            .filter(|value| !value.is_empty())
    }
}
async fn active(user: &User, session: &Session) -> laravel::Result<OrganizationMembership> {
    active_organization::resolve(user, session).await?.or_abort(404)
}

async fn related_owner_ids(membership: &OrganizationMembership) -> laravel::Result<Option<Vec<u64>>> {
    if matches!(membership.role, MembershipRole::Owner | MembershipRole::Admin) {
        return Ok(None);
    }
    let properties = crate::http::handlers::properties::accessible(membership)
        .await?
        .get()
        .await?;
    let property_ids: Vec<_> = properties.iter().map(|property| property.id).collect();
    if property_ids.is_empty() {
        return Ok(Some(Vec::new()));
    }
    let ownerships = PropertyOwnership::query()
        .filter(PropertyOwnership::organization_id.eq(membership.organization_id))
        .filter(PropertyOwnership::property_id.is_in(property_ids))
        .get()
        .await?;
    let mut ids: Vec<_> = ownerships.iter().map(|row| row.owner_id).collect();
    ids.sort_unstable();
    ids.dedup();
    Ok(Some(ids))
}

async fn owner_ownerships(
    membership: &OrganizationMembership,
    owner_id: u64,
) -> laravel::Result<Vec<serde_json::Value>> {
    let properties = crate::http::handlers::properties::accessible(membership)
        .await?
        .get()
        .await?;
    let property_ids: Vec<_> = properties.iter().map(|property| property.id).collect();
    if property_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = PropertyOwnership::query()
        .filter(PropertyOwnership::organization_id.eq(membership.organization_id))
        .filter(PropertyOwnership::owner_id.eq(owner_id))
        .filter(PropertyOwnership::property_id.is_in(property_ids.clone()))
        .order_by(PropertyOwnership::start_date.desc())
        .get()
        .await?;
    let properties = Property::query()
        .filter(Property::organization_id.eq(membership.organization_id))
        .filter(Property::id.is_in(property_ids))
        .get()
        .await?;
    let community_ids: Vec<_> = properties.iter().map(|property| property.community_id).collect();
    let communities = Community::query()
        .filter(Community::organization_id.eq(membership.organization_id))
        .filter(Community::id.is_in(community_ids))
        .get()
        .await?;
    let today = laravel::time::today();
    Ok(rows
        .iter()
        .filter_map(|row| {
            let property = properties.iter().find(|property| property.id == row.property_id)?;
            Some(json!({
                "id": row.id.to_string(),
                "ownership_percentage": row.ownership_percentage,
                "start_date": row.start_date.to_string(),
                "end_date": row.end_date.map(|date| date.to_string()),
                "current": crate::http::handlers::property_ownerships::is_current(row, today),
                "property": {
                    "id": property.id.to_string(),
                    "name": property.name,
                    "reference": property.reference,
                    "community": communities.iter().find(|community| community.id == property.community_id).map(|community| community.name.clone()),
                }
            }))
        })
        .collect())
}
pub async fn index(
    user: Authenticated<User>,
    session: Session,
    Query(filters): Query<Filters>,
) -> laravel::Result<Page> {
    let m = active(&user, &session).await?;
    let owner_ids = related_owner_ids(&m).await?;
    let base = Owner::query()
        .filter(Owner::organization_id.eq(m.organization_id))
        .filter(owner_ids.as_ref().map(|ids| Owner::id.is_in(ids.clone())));
    let counts = json!({"total":base.clone().count().await?,"active":base.clone().filter(Owner::status.eq(OwnerStatus::Active)).count().await?,"inactive":base.clone().filter(Owner::status.eq(OwnerStatus::Inactive)).count().await?,"archived":base.filter(Owner::status.eq(OwnerStatus::Archived)).count().await?});
    let owners = Owner::query()
        .filter(Owner::organization_id.eq(m.organization_id))
        .filter(owner_ids.map(|ids| Owner::id.is_in(ids)))
        .filter(filters.q.as_deref().map(|q| {
            Owner::first_name.contains(q)
                | Owner::last_name.contains(q)
                | Owner::company_name.contains(q)
                | Owner::tax_id.contains(q)
                | Owner::email.contains(q)
        }))
        .filter(filters.status.map(|s| Owner::status.eq(s)))
        .filter(filters.owner_type.map(|t| Owner::owner_type.eq(t)))
        .order_by(match filters.sort.as_deref() {
            Some("name_desc") => Owner::last_name.desc(),
            Some("newest") => Owner::created_at.desc(),
            _ => Owner::last_name.asc(),
        })
        .order_by(Owner::id)
        .simple_paginate(25)
        .await?
        .with_query_string();
    Ok(inertia::render(
        "Owners/Index",
        props! {
            owners => owners,
            counts => counts,
            filters => json!({"q":filters.q,"status":filters.status,"owner_type":filters.owner_type,"sort":filters.sort}),
            canManage => user.can(OwnerPolicy::manage, &m).await?,
            workspace => Workspace::load(&user,Some(&m)).await?,
        },
    ))
}
pub async fn create(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let m = active(&user, &session).await?;
    user.authorize(OwnerPolicy::manage, &m).await?;
    Ok(inertia::render(
        "Owners/Form",
        props! {owner=>None::<Owner>,workspace=>Workspace::load(&user,Some(&m)).await?},
    ))
}
pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(form): Valid<OwnerForm>,
) -> laravel::Result<Redirect> {
    let m = active(&user, &session).await?;
    user.authorize(OwnerPolicy::manage, &m).await?;
    form.validate_identity()?;
    let first_name = form.individual_first_name();
    let last_name = form.individual_last_name();
    let company_name = form.company_name();
    let result = create!(Owner {
        organization_id: m.organization_id,
        owner_type: form.owner_type,
        first_name: &first_name,
        last_name: &last_name,
        company_name: &company_name,
        tax_id: form.normalized_tax_id(),
        email: &form.email,
        phone: &form.phone,
        address: &form.address,
        postal_code: &form.postal_code,
        city: &form.city,
        province: &form.province,
        country: &form.country,
        preferred_language: &form.preferred_language,
        notes: &form.notes,
        status: OwnerStatus::Active
    })
    .await;
    if result.as_ref().is_err_and(laravel::db::is_unique_violation) {
        invalid!(tax_id=>"Ya existe un propietario con ese identificador fiscal en la organización.");
    }
    let owner = result?;
    Ok(redirect!(show, owner.id).with("status", "Propietario creado."))
}
async fn find(user: &User, m: &OrganizationMembership, id: u64) -> laravel::Result<(Owner, bool)> {
    let owner_ids = related_owner_ids(m).await?;
    let owner = Owner::query()
        .filter(Owner::organization_id.eq(m.organization_id))
        .filter(Owner::id.eq(super::supported_id(id)?))
        .first()
        .await?
        .or_abort(404)?;
    let related = owner_ids.is_none_or(|ids| ids.contains(&owner.id));
    if !related {
        return Err(laravel::abort(404));
    }
    user.authorize(OwnerPolicy::view, (&owner, m, &related)).await?;
    Ok((owner, related))
}
pub async fn show(user: Authenticated<User>, session: Session, Params(id): Params<u64>) -> laravel::Result<Page> {
    let m = active(&user, &session).await?;
    let (owner, _) = find(&user, &m, id).await?;
    let ownerships = owner_ownerships(&m, owner.id).await?;
    let documents = crate::http::handlers::documents::related_by_owner(&m, owner.id).await?;
    Ok(inertia::render(
        "Owners/Show",
        props! {
            owner => owner,
            ownerships => ownerships,
            documents => documents,
            canManage => user.can(OwnerPolicy::manage, &m).await?,
            workspace => Workspace::load(&user,Some(&m)).await?,
        },
    ))
}
pub async fn edit(user: Authenticated<User>, session: Session, Params(id): Params<u64>) -> laravel::Result<Page> {
    let m = active(&user, &session).await?;
    user.authorize(OwnerPolicy::manage, &m).await?;
    let (owner, _) = find(&user, &m, id).await?;
    Ok(inertia::render(
        "Owners/Form",
        props! {owner=>owner,workspace=>Workspace::load(&user,Some(&m)).await?},
    ))
}
pub async fn update(
    user: Authenticated<User>,
    session: Session,
    Params(id): Params<u64>,
    Valid(form): Valid<OwnerForm>,
) -> laravel::Result<Redirect> {
    let m = active(&user, &session).await?;
    user.authorize(OwnerPolicy::manage, &m).await?;
    let (mut owner, _) = find(&user, &m, id).await?;
    form.validate_identity()?;
    let first_name = form.individual_first_name();
    let last_name = form.individual_last_name();
    let company_name = form.company_name();
    let result = update!(owner {
        owner_type: form.owner_type,
        first_name: &first_name,
        last_name: &last_name,
        company_name: &company_name,
        tax_id: form.normalized_tax_id(),
        email: &form.email,
        phone: &form.phone,
        address: &form.address,
        postal_code: &form.postal_code,
        city: &form.city,
        province: &form.province,
        country: &form.country,
        preferred_language: &form.preferred_language,
        notes: &form.notes
    })
    .await;
    if result.as_ref().is_err_and(laravel::db::is_unique_violation) {
        invalid!(tax_id=>"Ya existe un propietario con ese identificador fiscal en la organización.");
    }
    result?;
    Ok(redirect!(show, id).with("status", "Propietario actualizado."))
}
#[laravel::input]
#[validate(authenticated)]
pub struct StatusForm {
    status: OwnerStatus,
}
pub async fn status(
    user: Authenticated<User>,
    session: Session,
    Params(id): Params<u64>,
    Valid(form): Valid<StatusForm>,
) -> laravel::Result<Redirect> {
    let m = active(&user, &session).await?;
    user.authorize(OwnerPolicy::manage, &m).await?;
    user.authorize(OwnerPolicy::manage, &m).await?;
    let (mut owner, _) = find(&user, &m, id).await?;
    update!(owner { status: form.status }).await?;
    Ok(redirect!(show, id).with("status", "Estado actualizado."))
}
