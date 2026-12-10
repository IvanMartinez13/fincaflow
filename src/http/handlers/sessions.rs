use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{InvalidInput, ValidRequest, invalid};

use crate::models::User;

use super::dashboard;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(
        required.message("Introduce tu correo electrónico."),
        email.message("Introduce un correo electrónico válido."),
        max_length(255).message("El correo electrónico no puede superar los 255 caracteres.")
    )]
    email: String,
    #[validate(
        required.message("Introduce tu contraseña."),
        invalid = "Introduce una contraseña válida de hasta 72 bytes."
    )]
    password: Password,
    #[serde(default)]
    #[validate(invalid = "Elige si quieres mantener la sesión iniciada.")]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("Auth/Login", props! {})
}

pub async fn store(auth: Auth<User>, form: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let key = format!("login:{}|{}", form.email, form.request().ip());
    rate_limit::attempt(&key, Limit::per_minute(5)).await??;

    if let Err(error) = auth.attempt(&form.email, &form.password).remember(form.remember).await {
        if error.is::<InvalidInput>() {
            invalid!(email => "El correo electrónico o la contraseña no son correctos.");
        }
        return Err(error);
    }

    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(redirect!(create))
}
