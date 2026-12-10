use laravel::db::{Transaction, col, raw};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("organizations", |table| {
            table.id();
            table.string("name");
            table.string("slug").length(80).unique();
            table.string("status").length(16);
            table.timestamps();

            table.check("organizations_status_check", col("status").is_in(["active", "inactive"]));
            table.check("organizations_slug_check", raw!("slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'"));
        })
        .await?;

    tx.schema()
        .create("organization_memberships", |table| {
            table.id();
            table.foreign_id("organization_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().restrict_on_delete();
            table.string("role").length(16);
            table.string("status").length(16);
            table.timestamps();

            table.unique(["organization_id", "user_id"]);
            table.index(["user_id", "status", "organization_id"]);
            table.index(["organization_id", "status", "role"]);
            table.check(
                "organization_memberships_role_check",
                col("role").is_in(["owner", "admin", "manager", "employee"]),
            );
            table.check(
                "organization_memberships_status_check",
                col("status").is_in(["active", "inactive"]),
            );
        })
        .await
}
