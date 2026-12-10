use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{InvalidInput, invalid};

use crate::models::User;

use super::sessions;

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct NewPassword {
    #[validate(required.message("El enlace de recuperación no es válido."))]
    token: String,
    #[transform(lowercase)]
    #[validate(
        required.message("El enlace de recuperación no es válido."),
        email.message("El enlace de recuperación no es válido."),
        max_length(255).message("El enlace de recuperación no es válido.")
    )]
    email: String,
    #[validate(
        required.message("Introduce una contraseña nueva."),
        password(min = 12).message("Usa al menos 12 caracteres."),
        confirmed.message("Las contraseñas no coinciden."),
        invalid = "Introduce una contraseña válida de hasta 72 bytes."
    )]
    password: Password,
}

#[laravel::auth::page(reset_password)]
pub async fn edit(
    passwords: Passwords<User>,
    Params(token): Params<String>,
    Query(ResetLink { email }): Query<ResetLink>,
) -> laravel::Result<Page> {
    if passwords.validate(&email, &token).await?.is_none() {
        return Ok(inertia::render("Auth/ResetPassword", props! { reset => None::<()> }));
    }

    Ok(inertia::render(
        "Auth/ResetPassword",
        props! {
            reset => serde_json::json!({ "email": email, "token": token }),
        },
    ))
}

pub async fn update(passwords: Passwords<User>, Valid(form): Valid<NewPassword>) -> laravel::Result<Redirect> {
    if let Err(error) = passwords.reset(&form.email, &form.token, &form.password).await {
        if error.is::<InvalidInput>() {
            invalid!(email => "El enlace de recuperación ya no es válido. Solicita uno nuevo.");
        }
        return Err(error);
    }

    Ok(redirect!(sessions::create).with("status", "Tu contraseña se ha actualizado."))
}
