use laravel::db::{Transaction, query};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    query!(tx, "CREATE SEQUENCE incidents_reference_sequence START WITH 1")
        .statement()
        .await?;
    query!(tx, "ALTER TABLE organization_memberships
        ADD CONSTRAINT memberships_user_organization_unique UNIQUE (user_id, organization_id),
        ADD CONSTRAINT memberships_id_user_organization_unique UNIQUE (id, user_id, organization_id)")
        .statement()
        .await?;
    query!(tx, "ALTER TABLE properties
        ADD CONSTRAINT properties_id_community_organization_unique UNIQUE (id, community_id, organization_id)")
        .statement()
        .await?;

    tx.schema()
        .create("incidents", |table| {
            table.id();
            table.big_integer("organization_id");
            table.big_integer("community_id");
            table.big_integer("property_id").nullable();
            table.string("reference").length(24);
            table.string("title").length(255);
            table.text("description");
            table.string("category").length(24);
            table.string("priority").length(16);
            table.string("status").length(20);
            table.big_integer("reported_by_user_id");
            table.big_integer("assigned_membership_id").nullable();
            table.timestamp("reported_at");
            table.date("due_date").nullable();
            table.timestamp("resolved_at").nullable();
            table.timestamp("closed_at").nullable();
            table.timestamps();
            table.unique(["organization_id", "reference"]);
            table.unique(["id", "organization_id"]);
            table.unique(["id", "community_id", "organization_id"]);
            table.index(["organization_id", "community_id", "status", "reported_at"]);
            table.index(["organization_id", "property_id", "status"]);
            table.index(["organization_id", "assigned_membership_id", "status"]);
            table.check("incidents_status_check", laravel::db::col("status").is_in(["open", "in_progress", "pending", "resolved", "closed"]));
            table.check("incidents_priority_check", laravel::db::col("priority").is_in(["low", "medium", "high", "urgent"]));
            table.check("incidents_category_check", laravel::db::col("category").is_in(["plumbing", "electricity", "elevator", "maintenance", "cleaning", "security", "coexistence", "structural", "other"]));
            table.check(
                "incidents_resolution_dates_check",
                laravel::db::raw!("(status IN ('open', 'in_progress', 'pending') AND resolved_at IS NULL AND closed_at IS NULL) OR (status = 'resolved' AND resolved_at IS NOT NULL AND closed_at IS NULL) OR (status = 'closed' AND resolved_at IS NOT NULL AND closed_at IS NOT NULL)"),
            );
        })
        .await?;

    query!(tx, "ALTER TABLE incidents
        ADD CONSTRAINT incidents_community_organization_fk FOREIGN KEY (community_id, organization_id)
            REFERENCES communities (id, organization_id) ON DELETE RESTRICT,
        ADD CONSTRAINT incidents_property_community_organization_fk FOREIGN KEY (property_id, community_id, organization_id)
            REFERENCES properties (id, community_id, organization_id) ON DELETE RESTRICT,
        ADD CONSTRAINT incidents_reporter_organization_fk FOREIGN KEY (reported_by_user_id, organization_id)
            REFERENCES organization_memberships (user_id, organization_id) ON DELETE RESTRICT,
        ADD CONSTRAINT incidents_assignment_organization_fk FOREIGN KEY (assigned_membership_id, organization_id)
            REFERENCES organization_memberships (id, organization_id) ON DELETE RESTRICT")
        .statement()
        .await?;

    tx.schema()
        .create("incident_activities", |table| {
            table.id();
            table.big_integer("organization_id");
            table.big_integer("community_id");
            table.big_integer("incident_id");
            table.big_integer("user_id");
            table.big_integer("organization_membership_id");
            table.string("activity_type").length(24);
            table.string("old_value").nullable();
            table.string("new_value").nullable();
            table.text("body").nullable();
            table.timestamps();
            table.index(["organization_id", "incident_id", "created_at"]);
            table.check("incident_activities_type_check", laravel::db::col("activity_type").is_in(["created", "status_changed", "priority_changed", "assignment_changed", "comment"]));
        })
        .await?;

    query!(tx, "ALTER TABLE incident_activities
        ADD CONSTRAINT incident_activities_incident_organization_fk FOREIGN KEY (incident_id, organization_id)
            REFERENCES incidents (id, organization_id) ON DELETE RESTRICT,
        ADD CONSTRAINT incident_activities_community_organization_fk FOREIGN KEY (community_id, organization_id)
            REFERENCES communities (id, organization_id) ON DELETE RESTRICT,
        ADD CONSTRAINT incident_activities_actor_membership_fk FOREIGN KEY (organization_membership_id, user_id, organization_id)
            REFERENCES organization_memberships (id, user_id, organization_id) ON DELETE RESTRICT")
        .statement()
        .await?;

    Ok(())
}
