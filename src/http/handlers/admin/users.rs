use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::users;
use crate::models::{OrganizationMembership, User};

use crate::http::handlers::supported_id;

#[laravel::query]
pub struct Filters {
    #[validate(max_length(100))]
    q: Option<String>,
    active: Option<bool>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Profile {
    #[validate(required.message("Introduce el nombre."), max_length(255).message("El nombre es demasiado largo."))]
    name: String,
    #[transform(lowercase)]
    #[validate(required.message("Introduce el correo."), email.message("Introduce un correo válido."), max_length(255).message("El correo es demasiado largo."))]
    email: String,
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let users = User::query()
        .filter(
            filters
                .q
                .as_deref()
                .map(|q| User::name.contains(q) | User::email.contains(q)),
        )
        .filter(filters.active.map(|active| User::is_active.eq(active)))
        .order_by(User::name)
        .order_by(User::id)
        .simple_paginate(25)
        .await?
        .map(|user| summary(&user));

    Ok(inertia::render(
        "Admin/Users",
        props! {
            users => users,
            filters => json!({ "q": filters.q, "active": filters.active }),
        },
    ))
}

pub async fn show(Params(id): Params<u64>) -> laravel::Result<Page> {
    let user = User::find(supported_id(id)?).await?.or_abort(404)?;
    let memberships = user
        .organization_memberships()
        .with(OrganizationMembership::organization)
        .order_by(OrganizationMembership::id)
        .simple_paginate(25)
        .await?
        .map(|membership| {
            json!({
                "id": membership.organization_id.to_string(),
                "name": membership.organization.name,
                "role": membership.role,
                "status": membership.status,
            })
        });

    Ok(inertia::render(
        "Admin/User",
        props! { account => summary(&user), memberships => memberships },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<Profile>,
) -> laravel::Result<Redirect> {
    let id = supported_id(id)?;
    users::update_profile(&actor, id, &form.name, &form.email).await?;
    Ok(redirect!(show, id).with("status", "Datos de la cuenta actualizados."))
}

fn summary(user: &User) -> Value {
    json!({
        "id": user.id.to_string(),
        "name": user.name,
        "email": user.email,
        "active": user.is_active,
        "superadmin": user.is_superadmin,
        "createdAt": user.created_at,
        "updatedAt": user.updated_at,
    })
}
