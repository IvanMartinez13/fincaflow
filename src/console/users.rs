use laravel::config::app::Environment;
use laravel::console::{Console, command};
use laravel::model::create;
use laravel::validation::{Validate, ValidationError};

use crate::models::User;

#[derive(Validate)]
struct NewUser {
    #[validate(required.message("Introduce un nombre."), max_length(255).message("El nombre no puede superar los 255 caracteres."))]
    name: String,
    #[validate(
        required.message("Introduce un correo electrónico."),
        email.message("Introduce un correo electrónico válido."),
        max_length(255).message("El correo electrónico no puede superar los 255 caracteres."),
        unique(User::email).message("Ya hay una cuenta con ese correo electrónico.")
    )]
    email: String,
    #[validate(password(min = 12).message("Usa al menos 12 caracteres."))]
    password: String,
}

/// Crea una cuenta de FincaFlow para desarrollo local.
#[command("user:create")]
async fn create_user(console: &mut Console) -> laravel::Result<()> {
    let environment = &laravel::config().app.env;
    if !matches!(environment, Environment::Local | Environment::Testing) {
        return Err(laravel::abort_with(
            403,
            "Este comando está reservado al entorno local y de pruebas.",
        ));
    }

    let name = console.ask("Nombre").required(true).await?;
    let email = console.ask("Correo electrónico").required(true).await?;
    let password = console
        .password("Contraseña")
        .required(true)
        .validate(|value: &String| {
            if value.len() <= 72 {
                Ok(())
            } else {
                Err("La contraseña no puede superar los 72 bytes.")
            }
        })
        .await?;
    let password = console
        .password("Repite la contraseña")
        .required(true)
        .validate(move |value: &String| {
            if value == &password {
                Ok(())
            } else {
                Err("Las contraseñas no coinciden.")
            }
        })
        .await?;
    let user = NewUser {
        name: name.trim().to_owned(),
        email: email.trim().to_lowercase(),
        password,
    };

    match user.validate().await {
        Ok(()) => {}
        Err(ValidationError::Invalid(errors)) => {
            for messages in errors.errors().values() {
                for message in messages {
                    console.error(message);
                }
            }
            return Err(errors.into());
        }
        Err(ValidationError::Failed(error)) => return Err(error),
    }

    create!(User {
        name: &user.name,
        email: &user.email,
        password: &user.password,
    })
    .await?;

    console.success("Cuenta creada.");

    Ok(())
}
