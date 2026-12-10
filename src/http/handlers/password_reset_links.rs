use laravel::auth::Passwords;
use laravel::inertia::{self, Page, props};
use laravel::mail;
use laravel::prelude::*;

use crate::mail::ResetPassword;
use crate::models::User;

use super::passwords;

#[laravel::input]
#[validate(anyone)]
pub struct RequestReset {
    #[transform(lowercase)]
    #[validate(
        required.message("Introduce tu correo electrónico."),
        email.message("Introduce un correo electrónico válido."),
        max_length(255).message("El correo electrónico no puede superar los 255 caracteres.")
    )]
    email: String,
}

pub async fn create() -> Page {
    inertia::render("Auth/ForgotPassword", props! {})
}

pub async fn store(passwords: Passwords<User>, Valid(form): Valid<RequestReset>) -> laravel::Result<Redirect> {
    passwords
        .send_reset_link_with(&form.email, async |user, token| {
            let url = route!(passwords::edit, token = &token, email = &form.email)?;

            mail::to(&user)
                .queue(ResetPassword {
                    url,
                    name: user.name.clone(),
                    year: laravel::now().year(),
                })
                .await
        })
        .await?;

    Ok(redirect!(create).with(
        "status",
        "Si hay una cuenta con ese correo, recibirás un enlace para restablecer tu contraseña.",
    ))
}
