use laravel::auth::UserProvider;
use laravel::db;
use laravel::hash::PasswordHash;

use super::user::{SessionIdentity, User};

#[laravel::container::singleton]
pub struct ActiveUsers;

impl UserProvider for ActiveUsers {
    type User = User;

    async fn find(&self, identity: &SessionIdentity) -> laravel::Result<Option<User>> {
        let (id, generation) = identity.parts();
        User::query()
            .filter(User::id.eq(id) & User::is_active.eq(true) & User::session_generation.eq(generation))
            .first()
            .await
    }

    async fn find_for_login(&self, email: &str) -> laravel::Result<Option<User>> {
        User::query()
            .filter(User::email.eq(email) & User::is_active.eq(true))
            .first()
            .await
    }

    async fn update_password(&self, user: &User, password: &PasswordHash) -> laravel::Result<()> {
        let (id, generation) = (user.id, user.session_generation);
        let now = laravel::now();
        let changed = db::query!(
            "UPDATE users SET password = {password}, updated_at = {now}
            WHERE id = {id} AND is_active AND session_generation = {generation}"
        )
        .update()
        .await?;
        if changed != 1 {
            return Err(laravel::abort(401));
        }
        Ok(())
    }

    async fn update_remember_token(&self, user: &User, token: &str) -> laravel::Result<()> {
        let (id, generation) = (user.id, user.session_generation);
        db::query!(
            "UPDATE users SET remember_token = {token}
            WHERE id = {id} AND is_active AND session_generation = {generation}"
        )
        .update()
        .await?;
        Ok(())
    }
}
