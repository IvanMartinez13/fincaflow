use laravel::config::app::Environment;
use laravel::console::{Console, command};
use laravel::db;
use laravel::model::update;

use crate::actions::administration;
use crate::models::User;

/// Promociona una cuenta existente a superadministrador en el entorno local.
#[command("user:promote")]
async fn promote(console: &mut Console) -> laravel::Result<()> {
    if laravel::config().app.env != Environment::Local {
        return Err(laravel::abort_with(
            403,
            "Este comando solo está disponible con APP_ENV=local.",
        ));
    }
    let email = console.ask("Correo electrónico de la cuenta").required(true).await?;
    let email = email.trim().to_lowercase();
    if !console
        .confirm(format!("¿Conceder acceso global a {email}?"))
        .default(false)
        .await?
    {
        return Ok(());
    }

    db::transaction(async |_| {
        administration::lock().await?;
        let mut user = User::query()
            .filter(User::email.eq(&email) & User::is_active.eq(true))
            .first()
            .await?
            .ok_or_else(|| laravel::abort_with(404, "No hay una cuenta activa con ese correo."))?;
        update!(user { is_superadmin: true }).await?;
        Ok(())
    })
    .await?;
    console.success("Cuenta promocionada.");
    Ok(())
}
