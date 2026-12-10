use laravel::db;
use laravel::prelude::*;

use crate::models::{User, UserPolicy};

// Serialize changes to account access and ownership before locking individual organizations.
pub async fn lock() -> laravel::Result<()> {
    db::query!("SELECT 1 FROM pg_advisory_xact_lock(6170, 3)")
        .select_one()
        .await?;
    Ok(())
}

pub async fn authorize(actor: &User) -> laravel::Result<()> {
    let actor = current_actor(actor).await?;
    actor.authorize(UserPolicy::administer, ()).await
}

pub async fn current_actor(actor: &User) -> laravel::Result<User> {
    User::find(actor.id)
        .await?
        .filter(|user| user.is_active && user.session_generation == actor.session_generation)
        .or_abort(403)
}
