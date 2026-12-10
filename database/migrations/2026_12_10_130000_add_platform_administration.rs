use laravel::db::{Transaction, query};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.boolean("is_active").default(true);
            table.boolean("is_superadmin").default(false);
            table.big_integer("session_generation").default(0);
        })
        .await?;

    tx.schema()
        .create("invitations", |table| {
            table.id();
            table.foreign_id("organization_id").nullable().constrained().cascade_on_delete();
            table.foreign_id("inviter_id").references("users").restrict_on_delete();
            table.string("email");
            table.string("role").length(16).nullable();
            table.string("token_digest").length(64).unique();
            table.timestamp("expires_at");
            table.timestamp("accepted_at").nullable();
            table.timestamp("cancelled_at").nullable();
            table.timestamps();
        })
        .await?;

    query!(tx, "ALTER TABLE invitations ADD CONSTRAINT invitations_scope_check CHECK (
        (organization_id IS NULL AND role IS NULL) OR
        (organization_id IS NOT NULL AND role IS NOT NULL AND role IN ('owner', 'admin', 'manager', 'employee'))
    )").statement().await?;
    query!(tx, "CREATE UNIQUE INDEX invitations_pending_recipient ON invitations (organization_id, email)
        NULLS NOT DISTINCT WHERE accepted_at IS NULL AND cancelled_at IS NULL").statement().await?;

    Ok(())
}
