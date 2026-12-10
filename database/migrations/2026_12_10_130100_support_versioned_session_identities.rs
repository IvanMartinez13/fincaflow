use laravel::db::{Transaction, query};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // The database session driver stores the guard's serialized identity.
    query!(tx, "ALTER TABLE sessions ALTER COLUMN user_id TYPE text USING user_id::text")
        .statement()
        .await?;
    Ok(())
}
