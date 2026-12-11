use laravel::db::{Transaction, query};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("documents", |table| {
            table.id();
            table.big_integer("organization_id");
            table.big_integer("community_id").nullable();
            table.big_integer("property_id").nullable();
            table.big_integer("incident_id").nullable();
            table.big_integer("owner_id").nullable();
            table.big_integer("uploaded_by_user_id");
            table.string("title").length(255);
            table.text("description").nullable();
            table.string("category").length(24);
            table.string("original_filename").length(255);
            table.string("storage_path").length(512);
            table.string("disk").length(64);
            table.string("mime_type").length(128);
            table.big_integer("size_bytes");
            table.date("document_date").nullable();
            table.string("status").length(16);
            table.timestamps();
            table.unique(["disk", "storage_path"]);
            table.unique(["id", "organization_id"]);
            table.index(["organization_id", "community_id", "status", "created_at"]);
            table.index(["organization_id", "property_id", "created_at"]);
            table.index(["organization_id", "incident_id", "created_at"]);
            table.index(["organization_id", "owner_id", "created_at"]);
            table.check("documents_category_check", laravel::db::col("category").is_in(["minutes", "contract", "invoice", "quotation", "insurance", "certificate", "maintenance", "photograph", "other"]));
            table.check("documents_status_check", laravel::db::col("status").is_in(["active", "archived"]));
            table.check("documents_size_check", laravel::db::col("size_bytes").gt(0));
            table.check("documents_entity_community_check", laravel::db::raw!("(property_id IS NULL AND incident_id IS NULL) OR community_id IS NOT NULL"));
        })
        .await?;

    query!(tx, "ALTER TABLE documents
        ADD CONSTRAINT documents_community_organization_fk FOREIGN KEY (community_id, organization_id)
            REFERENCES communities (id, organization_id) ON DELETE RESTRICT,
        ADD CONSTRAINT documents_property_community_organization_fk FOREIGN KEY (property_id, community_id, organization_id)
            REFERENCES properties (id, community_id, organization_id) ON DELETE RESTRICT,
        ADD CONSTRAINT documents_incident_community_organization_fk FOREIGN KEY (incident_id, community_id, organization_id)
            REFERENCES incidents (id, community_id, organization_id) ON DELETE RESTRICT,
        ADD CONSTRAINT documents_owner_organization_fk FOREIGN KEY (owner_id, organization_id)
            REFERENCES owners (id, organization_id) ON DELETE RESTRICT,
        ADD CONSTRAINT documents_uploader_organization_fk FOREIGN KEY (uploaded_by_user_id, organization_id)
            REFERENCES organization_memberships (user_id, organization_id) ON DELETE RESTRICT")
        .statement()
        .await?;
    Ok(())
}
