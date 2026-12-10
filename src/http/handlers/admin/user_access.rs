use laravel::prelude::*;

use crate::http::handlers::supported_id;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct Access {
    #[validate(invalid = "Selecciona el estado de la cuenta.")]
    active: bool,
    #[validate(invalid = "Selecciona el acceso a la plataforma.")]
    superadmin: bool,
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Params(id): Params<u64>,
    Valid(form): Valid<Access>,
) -> laravel::Result<Redirect> {
    let id = supported_id(id)?;
    crate::actions::users::update_access(&actor, id, form.active, form.superadmin).await?;
    if id == actor.id && !(form.active && form.superadmin) {
        return Ok(redirect!(crate::http::handlers::dashboard::show));
    }
    Ok(redirect!(super::users::show, id).with("status", "Acceso de la cuenta actualizado."))
}
