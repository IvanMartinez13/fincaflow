use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::organizations;
use crate::models::{Organization, OrganizationMembership, OrganizationStatus, User};

use crate::http::handlers::supported_id;

#[laravel::query]
pub struct Filters {
    #[validate(max_length(100))]
    q: Option<String>,
    status: Option<OrganizationStatus>,
    sort: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct OrganizationForm {
    #[validate(required.message("Introduce el nombre."), max_length(255).message("El nombre es demasiado largo."))]
    name: String,
    #[transform(lowercase)]
    #[validate(required.message("Introduce el identificador."), max_length(80).message("El identificador es demasiado largo."),
        regex(r"\A[a-z0-9]+(-[a-z0-9]+)*\z").message("Usa letras minúsculas, números y guiones entre palabras."))]
    slug: String,
    #[validate(invalid = "Selecciona un estado válido.")]
    status: OrganizationStatus,
    #[transform(lowercase)]
    #[validate(email.message("Introduce un correo válido."), max_length(255).message("El correo es demasiado largo."))]
    owner_email: Option<String>,
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let rows = Organization::query()
        .filter(
            filters
                .q
                .as_deref()
                .map(|q| Organization::name.contains(q) | Organization::slug.contains(q)),
        )
        .filter(filters.status.map(|status| Organization::status.eq(status)))
        .order_by(match filters.sort.as_deref() {
            Some("newest") => Organization::created_at.desc(),
            Some("name_desc") => Organization::name.desc(),
            _ => Organization::name.asc(),
        })
        .order_by(Organization::id)
        .simple_paginate(25)
        .await?
        .map(|organization| summary(&organization));

    Ok(inertia::render(
        "Admin/Organizations",
        props! {
            organizations => rows,
            filters => json!({ "q": filters.q, "status": filters.status, "sort": filters.sort }),
        },
    ))
}

pub async fn create() -> Page {
    inertia::render("Admin/OrganizationForm", props! { organization => None::<Value> })
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<OrganizationForm>,
) -> laravel::Result<Redirect> {
    let Some(email) = form.owner_email.as_deref() else {
        laravel::validation::invalid!(owner_email => "Introduce el correo de la persona titular.");
    };
    let organization = organizations::create_as_admin(&actor, &form.name, &form.slug, form.status, email).await?;

    Ok(redirect!(show, organization.id).with("status", "Organización creada."))
}

pub async fn show(Params(id): Params<u64>) -> laravel::Result<Page> {
    let organization = Organization::find(supported_id(id)?).await?.or_abort(404)?;
    let members = organization
        .memberships()
        .with(OrganizationMembership::user)
        .order_by(OrganizationMembership::id)
        .simple_paginate(25)
        .await?
        .map(|member| {
            json!({
                "id": member.user_id.to_string(),
                "name": member.user.name,
                "email": member.user.email,
                "role": member.role,
                "status": member.status,
                "accountActive": member.user.is_active,
            })
        });

    Ok(inertia::render(
        "Admin/Organization",
        props! { organization => summary(&organization), members => members },
    ))
}

pub async fn edit(Params(id): Params<u64>) -> laravel::Result<Page> {
    let organization = Organization::find(supported_id(id)?).await?.or_abort(404)?;
    Ok(inertia::render(
        "Admin/OrganizationForm",
        props! { organization => summary(&organization) },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<OrganizationForm>,
) -> laravel::Result<Redirect> {
    let id = supported_id(id)?;
    organizations::update(
        &actor,
        id,
        &form.name,
        &form.slug,
        form.status,
        form.owner_email.as_deref(),
    )
    .await?;
    Ok(redirect!(show, id).with("status", "Organización actualizada."))
}

fn summary(organization: &Organization) -> Value {
    json!({
        "id": organization.id.to_string(),
        "name": organization.name,
        "slug": organization.slug,
        "status": organization.status,
        "createdAt": organization.created_at,
        "updatedAt": organization.updated_at,
    })
}
