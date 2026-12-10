use laravel::config::app::Environment;
use laravel::console::{Console, command};
use laravel::validation::{Validate, ValidationError};

use crate::actions::organizations;
use crate::models::{Organization, User};

#[derive(Validate)]
struct NewOrganization {
    #[validate(required.message("Introduce el nombre de la organización."), max_length(255).message("El nombre no puede superar los 255 caracteres."))]
    name: String,
    #[validate(
        required.message("Introduce el identificador de la organización."),
        max_length(80).message("El identificador no puede superar los 80 caracteres."),
        regex(r"\A[a-z0-9]+(-[a-z0-9]+)*\z").message("Usa letras minúsculas, números y guiones entre palabras."),
        unique(Organization::slug).message("Ya existe una organización con ese identificador.")
    )]
    slug: String,
    #[validate(required.message("Introduce el correo del titular."), email.message("Introduce un correo electrónico válido."), max_length(255).message("El correo no puede superar los 255 caracteres."))]
    email: String,
}

/// Crea una organización y asigna un titular existente.
#[command("organization:create")]
async fn create_organization(console: &mut Console) -> laravel::Result<()> {
    if !matches!(laravel::config().app.env, Environment::Local | Environment::Testing) {
        return Err(laravel::abort_with(
            403,
            "Este comando está reservado al entorno local y de pruebas.",
        ));
    }

    let name = console.ask("Nombre de la organización").required(true).await?;
    let slug = console.ask("Identificador de la organización").required(true).await?;
    let email = console.ask("Correo electrónico del titular").required(true).await?;
    let input = NewOrganization {
        name: name.trim().to_owned(),
        slug: slug.trim().to_ascii_lowercase(),
        email: email.trim().to_lowercase(),
    };

    match input.validate().await {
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

    let owner = User::query().filter(User::email.eq(&input.email)).first().await?;
    let Some(owner) = owner else {
        return Err(laravel::abort_with(
            404,
            "El titular debe tener una cuenta de FincaFlow.",
        ));
    };

    let organization = organizations::create_with_owner(&input.name, &input.slug, &owner).await?;
    console.success(format!(
        "Organización creada: {} ({}).",
        organization.name, organization.slug
    ));
    Ok(())
}
