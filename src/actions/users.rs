use laravel::prelude::*;
use laravel::{db, model::update, validation::invalid};

use super::administration;
use crate::models::User;

pub async fn update_profile(actor: &User, id: u64, name: &str, email: &str) -> laravel::Result<()> {
    let result = db::transaction(async |_| {
        administration::lock().await?;
        administration::authorize(actor).await?;
        let mut user = User::find(id).await?.or_abort(404)?;
        let generation = user.session_generation + i64::from(user.email != email);
        update!(user {
            name: name,
            email: email,
            session_generation: generation
        })
        .await?;
        Ok(())
    })
    .await;
    if result.as_ref().is_err_and(db::is_unique_violation) {
        invalid!(email => "Ya existe una cuenta con ese correo.");
    }
    result
}

pub async fn update_access(actor: &User, id: u64, active: bool, superadmin: bool) -> laravel::Result<()> {
    db::transaction(async |_| {
        administration::lock().await?;
        administration::authorize(actor).await?;
        let mut user = User::find(id).await?.or_abort(404)?;

        if user.is_active
            && user.is_superadmin
            && !(active && superadmin)
            && !User::query()
                .filter(User::id.ne(id) & User::is_superadmin.eq(true) & User::is_active.eq(true))
                .exists()
                .await?
        {
            invalid!(access => "La plataforma debe conservar al menos un superadministrador activo.");
        }

        if user.is_active
            && !active
            && db::query!(
                "SELECT 1 FROM organization_memberships AS owned
                WHERE owned.user_id = {id} AND owned.role = 'owner' AND owned.status = 'active'
                  AND NOT EXISTS (
                    SELECT 1 FROM organization_memberships AS other
                    JOIN users ON users.id = other.user_id AND users.is_active
                    WHERE other.organization_id = owned.organization_id
                      AND other.user_id <> {id} AND other.role = 'owner' AND other.status = 'active'
                  ) LIMIT 1"
            )
            .select_one()
            .await?
            .is_some()
        {
            invalid!(access => "Asigna otro titular activo a las organizaciones de esta cuenta antes de desactivarla.");
        }

        let generation = user.session_generation + i64::from(user.is_active && !active);
        update!(user {
            is_active: active,
            is_superadmin: superadmin,
            session_generation: generation
        })
        .await?;
        Ok(())
    })
    .await
}
