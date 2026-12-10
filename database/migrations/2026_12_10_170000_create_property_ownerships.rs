use laravel::db::{Transaction, query};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    query!(tx, "ALTER TABLE owners ADD CONSTRAINT owners_id_organization_unique UNIQUE (id, organization_id)")
        .statement()
        .await?;

    tx.schema()
        .create("property_ownerships", |table| {
            table.id();
            table.big_integer("organization_id");
            table.big_integer("property_id");
            table.big_integer("owner_id");
            table.decimal("ownership_percentage", 8, 5);
            table.date("start_date");
            table.date("end_date").nullable();
            table.boolean("is_primary_contact").default(false);
            table.text("notes").nullable();
            table.timestamps();
            table.unique(["id", "organization_id"]);
            table.index(["organization_id", "property_id", "start_date"]);
            table.index(["organization_id", "owner_id", "start_date"]);
            table.check(
                "property_ownerships_percentage_check",
                laravel::db::col("ownership_percentage").gt(0)
                    & laravel::db::col("ownership_percentage").le(100),
            );
            table.check(
                "property_ownerships_dates_check",
                laravel::db::col("end_date").is_null()
                    | laravel::db::col("end_date").gt(laravel::db::col("start_date")),
            );
        })
        .await?;

    query!(tx, "ALTER TABLE property_ownerships
        ADD CONSTRAINT property_ownerships_property_org_fk
            FOREIGN KEY (property_id, organization_id) REFERENCES properties (id, organization_id) ON DELETE RESTRICT,
        ADD CONSTRAINT property_ownerships_owner_org_fk
            FOREIGN KEY (owner_id, organization_id) REFERENCES owners (id, organization_id) ON DELETE RESTRICT")
        .statement()
        .await?;

    Ok(())
}
