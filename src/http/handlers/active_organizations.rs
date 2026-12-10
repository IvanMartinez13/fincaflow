use laravel::auth::Authenticated;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;

use crate::http::active_organization;
use crate::http::workspace::Workspace;
use crate::models::User;

use super::dashboard;

#[laravel::input]
#[validate(authenticated)]
pub struct SelectOrganization {
    #[validate(
        required.message("Selecciona una organización."),
        max_length(80).message("El identificador de la organización no es válido."),
        regex(r"\A[a-z0-9]+(-[a-z0-9]+)*\z").message("El identificador de la organización no es válido.")
    )]
    slug: String,
}

pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Page> {
    let active = active_organization::resolve(&user, &session).await?;
    let active_slug = active.as_ref().map(|membership| &membership.organization.slug);
    let workspace = Workspace::load(&user, active.as_ref()).await?;

    Ok(inertia::render(
        "Organizations/Select",
        props! { organizations => &workspace.organizations, activeSlug => active_slug, workspace => &workspace },
    ))
}

pub async fn store(
    user: Authenticated<User>,
    session: Session,
    inertia: Inertia,
    Valid(form): Valid<SelectOrganization>,
) -> laravel::Result<Redirect> {
    active_organization::select(&user, &session, &form.slug).await?;
    inertia.clear_history();

    Ok(redirect!(dashboard::show))
}
