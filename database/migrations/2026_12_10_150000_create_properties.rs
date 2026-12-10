use laravel::db::{Transaction, query};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().create("properties", |table| {
        table.id();
        table.foreign_id("organization_id").constrained().restrict_on_delete();
        table.foreign_id("community_id").constrained().restrict_on_delete();
        table.string("reference").length(80);
        table.string("property_type").length(20);
        table.string("name").nullable();
        table.string("block").nullable();
        table.string("staircase").nullable();
        table.string("floor").nullable();
        table.string("door").nullable();
        table.string("cadastral_reference").length(32).nullable();
        table.decimal("built_area", 10, 2).nullable();
        table.decimal("usable_area", 10, 2).nullable();
        table.decimal("participation_coefficient", 8, 5).nullable();
        table.string("status").length(16);
        table.text("notes").nullable();
        table.timestamps();
        table.unique(["community_id", "reference"]);
        table.unique(["id", "organization_id"]);
        table.index(["organization_id", "community_id", "status"]);
        table.check("properties_type_check", laravel::db::col("property_type").is_in(["residential", "commercial", "garage", "storage", "office", "other"]));
        table.check("properties_status_check", laravel::db::col("status").is_in(["active", "inactive", "archived"]));
    }).await?;
    query!(tx, "ALTER TABLE properties ADD CONSTRAINT properties_community_organization_fk FOREIGN KEY (community_id, organization_id) REFERENCES communities (id, organization_id) ON DELETE RESTRICT").statement().await?;
    Ok(())
}
