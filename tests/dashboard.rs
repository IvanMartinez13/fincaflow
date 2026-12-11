use app::models::{
    Community, CommunityAssignment, Document, DocumentCategory, DocumentStatus, Incident, Invitation, MembershipRole,
    MembershipStatus, Organization, OrganizationMembership, Owner, Property, PropertyStatus, PropertyType, User,
};
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

async fn member(
    user: &User,
    organization: &Organization,
    role: MembershipRole,
) -> laravel::Result<OrganizationMembership> {
    OrganizationMembership::factory()
        .for_(OrganizationMembership::user, user)
        .for_(OrganizationMembership::organization, organization)
        .role(role)
        .create()
        .await
}

async fn community(organization: &Organization) -> laravel::Result<Community> {
    Community::factory()
        .for_(Community::organization, organization)
        .create()
        .await
}

async fn report(
    app: &Application,
    user: &User,
    community: &Community,
    title: &str,
    priority: &str,
    due_date: &str,
) -> laravel::Result<Incident> {
    app.post("/incidents")
        .acting_as(user)
        .with_session(json!({"active_organization_id": community.organization_id}))
        .form([
            ("community_id", community.id.to_string().as_str()),
            ("title", title),
            ("description", "Descripción de la incidencia"),
            ("category", "maintenance"),
            ("priority", priority),
            ("due_date", due_date),
        ])
        .await
        .assert_redirect();
    Ok(Incident::query()
        .filter(Incident::title.eq(title))
        .first()
        .await?
        .unwrap())
}

async fn document(
    user: &User,
    organization: &Organization,
    community: Option<&Community>,
    title: &str,
    category: DocumentCategory,
) -> laravel::Result<Document> {
    create!(Document {
        organization_id: organization.id,
        community_id: community.map(|c| c.id),
        uploaded_by_user_id: user.id,
        title: title,
        category: category,
        original_filename: "documento.pdf",
        storage_path: format!("test/{title}.pdf"),
        disk: "local",
        mime_type: "application/pdf",
        size_bytes: 256,
        status: DocumentStatus::Active,
    })
    .await
}

#[laravel::test]
async fn operational_dashboard_counts_snapshots_and_reopened_incidents_by_period(
    app: Application,
) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;
    let owner = User::factory().create().await?;
    let membership = member(&owner, &organization, MembershipRole::Owner).await?;
    let community = community(&organization).await?;
    let session = json!({"active_organization_id": organization.id});
    app.travel_to("2026-03-07T10:00:00Z".parse::<Timestamp>()?);
    report(&app, &owner, &community, "Aviso anterior", "low", "2026-03-17").await?;
    app.travel_to("2026-03-11T23:30:00Z".parse::<Timestamp>()?);
    let incident = report(&app, &owner, &community, "Avería que se reabre", "urgent", "2026-03-13").await?;
    for (date, status) in [
        ("2026-03-13T10:00:00Z", "resolved"),
        ("2026-03-13T15:00:00Z", "closed"),
        ("2026-03-14T10:00:00Z", "open"),
        ("2026-03-15T10:00:00Z", "resolved"),
        ("2026-03-16T10:00:00Z", "in_progress"),
    ] {
        app.travel_to(date.parse::<Timestamp>()?);
        app.patch(format!("/incidents/{}/status", incident.id))
            .acting_as(&owner)
            .with_session(session.clone())
            .form([("status", status)])
            .await
            .assert_redirect();
    }
    let _mail = laravel::mail::fake();
    create!(CommunityAssignment {
        organization_id: organization.id,
        community_id: community.id,
        organization_membership_id: membership.id,
    })
    .await?;
    app.patch(format!("/incidents/{}/assignment", incident.id))
        .acting_as(&owner)
        .with_session(session.clone())
        .form([("assigned_membership_id", membership.id.to_string())])
        .await
        .assert_redirect();
    app.travel_to("2026-03-17T10:00:00Z".parse::<Timestamp>()?);
    let today = report(&app, &owner, &community, "Vence hoy", "medium", "2026-03-17").await?;
    app.patch(format!("/incidents/{}/status", today.id))
        .acting_as(&owner)
        .with_session(session.clone())
        .form([("status", "closed")])
        .await
        .assert_redirect();
    let property = create!(Property::factory() {
        organization_id: organization.id, community_id: community.id, reference: "V-01",
        property_type: PropertyType::Residential, status: PropertyStatus::Active,
    })
    .await?;
    let garage = create!(Property::factory() {
        organization_id: organization.id, community_id: community.id, reference: "G-01",
        property_type: PropertyType::Garage, status: PropertyStatus::Active,
    })
    .await?;
    let legal_owner = Owner::factory()
        .for_(Owner::organization, &organization)
        .create()
        .await?;
    for (id, percentage) in [(property.id, "100"), (garage.id, "30.25")] {
        app.post(format!("/properties/{id}/ownerships"))
            .acting_as(&owner)
            .with_session(session.clone())
            .form([
                ("owner_id", legal_owner.id.to_string().as_str()),
                ("ownership_percentage", percentage),
                ("start_date", "2026-03-01"),
            ])
            .await
            .assert_redirect();
    }
    let previous_owner = Owner::factory()
        .for_(Owner::organization, &organization)
        .create()
        .await?;
    app.post(format!("/properties/{}/ownerships", garage.id))
        .acting_as(&owner)
        .with_session(session.clone())
        .form([
            ("owner_id", previous_owner.id.to_string().as_str()),
            ("ownership_percentage", "69.75"),
            ("start_date", "2026-03-01"),
            ("end_date", "2026-03-17"),
        ])
        .await
        .assert_redirect();
    document(
        &owner,
        &organization,
        Some(&community),
        "Acta",
        DocumentCategory::Minutes,
    )
    .await?;
    document(&owner, &organization, None, "Seguro", DocumentCategory::Insurance).await?;
    app.travel_to("2026-03-17T11:00:00Z".parse::<Timestamp>()?);
    app.post(format!("/incidents/{}/comments", incident.id))
        .acting_as(&owner)
        .with_session(session.clone())
        .form([("body", "Aviso al equipo técnico")])
        .await
        .assert_redirect();
    app.get("/dashboard?period=7")
        .acting_as(&owner)
        .with_session(session.clone())
        .await
        .assert_inertia()
        .component("Dashboard")
        .equals("filters.period", "7")
        .equals("overview.activeCommunities", 1)
        .equals("overview.ownerCount", 2)
        .equals("overview.incidentCount", 3)
        .equals("overview.openIncidents", 2)
        .equals("overview.statuses.open", 1)
        .equals("overview.statuses.in_progress", 1)
        .equals("overview.statuses.closed", 1)
        .equals("overview.priorities.urgent", 1)
        .equals("overview.priorities.low", 1)
        .equals("overview.priorities.medium", 1)
        .equals("overview.propertyTypes.residential", 1)
        .equals("overview.propertyTypes.garage", 1)
        .equals("overview.documentCategories.minutes", 1)
        .equals("overview.documentCategories.insurance", 1)
        .equals("overview.attention.urgent", 1)
        .equals("overview.attention.overdue", 1)
        .equals("overview.attention.unassigned", 1)
        .equals("overview.attention.mine", 1)
        .equals("overview.attention.incompleteOwnership", 1)
        .equals("overview.communityAttention.0.id", community.id.to_string())
        .equals("overview.period.reported", 2)
        .equals("overview.period.previousReported", 1)
        .equals("overview.period.resolved", 3)
        .equals("overview.evolution.1.date", "2026-03-12")
        .equals("overview.evolution.1.reported", 1)
        .has_count("overview.evolution", 7)
        .has_count("overview.activity", 10)
        .satisfies::<Vec<serde_json::Value>>("overview.activity", |events| {
            events
                .windows(2)
                .all(|pair| pair[0]["at"].as_str() >= pair[1]["at"].as_str())
                && events
                    .iter()
                    .any(|entry| entry["kind"] == "ownership_ended" && entry["actor"].is_null())
                && events
                    .iter()
                    .any(|entry| entry["kind"] == "incident_comment" && entry["actor"] == owner.name)
        });
    for (period, bins) in [("30", 30), ("90", 14), ("year", 3)] {
        app.get(format!("/dashboard?period={period}"))
            .acting_as(&owner)
            .with_session(session.clone())
            .await
            .assert_inertia()
            .has_count("overview.evolution", bins)
            .equals("overview.period.reported", 3)
            .equals("overview.period.resolved", 3)
            .equals("overview.openIncidents", 2);
    }
    for (path, key, id) in [
        ("/incidents?follow_up=overdue", "incidents", incident.id),
        ("/incidents?follow_up=mine", "incidents", incident.id),
        ("/properties?ownership=incomplete", "properties", garage.id),
    ] {
        app.get(path)
            .acting_as(&owner)
            .with_session(session.clone())
            .await
            .assert_inertia()
            .has_count(&format!("{key}.data"), 1)
            .satisfies::<serde_json::Value>(&format!("{key}.data.0.id"), |value| {
                value.as_u64() == Some(id) || value.as_str() == Some(id.to_string().as_str())
            });
    }
    Ok(())
}

#[laravel::test]
async fn dashboard_enforces_memberships_and_community_scope_for_metrics_activity_and_actions(
    app: Application,
) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;
    let foreign_organization = Organization::factory().create().await?;
    let owner = User::factory().create().await?;
    member(&owner, &organization, MembershipRole::Owner).await?;
    let foreign_user = User::factory().create().await?;
    member(&foreign_user, &foreign_organization, MembershipRole::Owner).await?;
    let assigned = community(&organization).await?;
    let unassigned = community(&organization).await?;
    let foreign = community(&foreign_organization).await?;
    let session = json!({"active_organization_id": organization.id});
    report(&app, &owner, &assigned, "Solo comunidad asignada", "high", "").await?;
    report(&app, &owner, &unassigned, "Comunidad ajena", "urgent", "").await?;
    report(&app, &foreign_user, &foreign, "Otra organización", "urgent", "").await?;
    document(
        &owner,
        &organization,
        Some(&assigned),
        "Autorizado",
        DocumentCategory::Contract,
    )
    .await?;
    document(
        &owner,
        &organization,
        Some(&unassigned),
        "Otra comunidad",
        DocumentCategory::Invoice,
    )
    .await?;
    document(&owner, &organization, None, "General", DocumentCategory::Certificate).await?;
    let linked = Owner::factory()
        .for_(Owner::organization, &organization)
        .create()
        .await?;
    let unrelated = Owner::factory()
        .for_(Owner::organization, &organization)
        .create()
        .await?;
    for (location, legal_owner) in [(&assigned, &linked), (&unassigned, &unrelated)] {
        let property = create!(Property::factory() {
            organization_id: organization.id, community_id: location.id, reference: "V-01",
            property_type: PropertyType::Residential, status: PropertyStatus::Active,
        })
        .await?;
        app.post(format!("/properties/{}/ownerships", property.id))
            .acting_as(&owner)
            .with_session(session.clone())
            .form([
                ("owner_id", legal_owner.id.to_string().as_str()),
                ("ownership_percentage", "100"),
                ("start_date", "2026-01-01"),
            ])
            .await
            .assert_redirect();
    }
    let admin = User::factory().create().await?;
    member(&admin, &organization, MembershipRole::Admin).await?;
    for user in [&owner, &admin] {
        app.get("/dashboard")
            .acting_as(user)
            .with_session(session.clone())
            .await
            .assert_inertia()
            .has_count("communities", 2)
            .equals("overview.incidentCount", 2)
            .equals("overview.documentCount", 3)
            .equals("overview.ownerCount", 2)
            .equals("actions.community", true)
            .equals("actions.property", true)
            .equals("actions.owner", true)
            .equals("actions.generalDocument", true)
            .equals("actions.incident", true);
        app.get(format!("/dashboard?community_id={}", unassigned.id))
            .acting_as(user)
            .with_session(session.clone())
            .await
            .assert_inertia()
            .equals("filters.communityId", unassigned.id.to_string())
            .equals("overview.incidentCount", 1)
            .equals("overview.ownerCount", 1)
            .equals("overview.documentCount", 1);
        app.get(format!("/dashboard?community_id={}", foreign.id))
            .acting_as(user)
            .with_session(session.clone())
            .await
            .assert_not_found();
    }
    for role in [MembershipRole::Manager, MembershipRole::Employee] {
        let worker = User::factory().create().await?;
        let mut membership = member(&worker, &organization, role).await?;
        create!(CommunityAssignment {
            organization_id: organization.id,
            community_id: assigned.id,
            organization_membership_id: membership.id,
        })
        .await?;
        let manages = role == MembershipRole::Manager;
        app.get("/dashboard")
            .acting_as(&worker)
            .with_session(session.clone())
            .await
            .assert_inertia()
            .has_count("communities", 1)
            .equals("overview.activeCommunities", 1)
            .equals("overview.incidentCount", 1)
            .equals("overview.period.reported", 1)
            .equals("overview.documentCount", 1)
            .equals("overview.ownerCount", 1)
            .equals("overview.propertyCount", 1)
            .equals("overview.attention.urgent", 0)
            .has_count("overview.activity", 3)
            .missing("overview.documentCategories.certificate")
            .equals("actions.community", false)
            .equals("actions.owner", false)
            .equals("actions.property", false)
            .equals("actions.incident", true)
            .equals("actions.communityDocument", manages)
            .equals("actions.incidentDocument", !manages)
            .equals("actions.generalDocument", false);
        for value in [
            unassigned.id.to_string(),
            foreign.id.to_string(),
            "malformado".to_owned(),
        ] {
            app.get(format!("/dashboard?community_id={value}"))
                .acting_as(&worker)
                .with_session(session.clone())
                .await
                .assert_not_found();
        }
        app.get("/dashboard?period=365")
            .acting_as(&worker)
            .with_session(session.clone())
            .await
            .assert_status(422);
        update!((membership) {status: MembershipStatus::Inactive}).await?;
        app.get("/dashboard")
            .acting_as(&worker)
            .with_session(session.clone())
            .await
            .assert_inertia()
            .equals("organization", ())
            .equals("overview.incidentCount", 0)
            .equals("actions.incident", false);
    }
    let platform_admin = User::factory().superadmin().create().await?;
    app.get("/dashboard")
        .acting_as(&platform_admin)
        .with_session(session.clone())
        .await
        .assert_inertia()
        .equals("overview.documentCount", 0)
        .equals("overview.ownerCount", 0)
        .has_count("overview.activity", 0);
    Ok(())
}

#[laravel::test]
async fn empty_organization_has_zero_counts_and_an_empty_activity_feed(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;
    let owner = User::factory().create().await?;
    member(&owner, &organization, MembershipRole::Owner).await?;
    let session = json!({"active_organization_id": organization.id});
    let response = app
        .get("/dashboard?period=7")
        .acting_as(&owner)
        .with_session(session)
        .await;
    let page = response.assert_inertia();
    page.equals("overview.activeCommunities", 0)
        .equals("overview.propertyCount", 0)
        .equals("overview.period.reported", 0)
        .equals("overview.attention.incompleteOwnership", 0)
        .has_count("overview.evolution", 7)
        .has_count("overview.activity", 0)
        .has_count("communities", 0)
        .equals("actions.community", true)
        .equals("actions.property", false)
        .equals("actions.incident", false);
    page.reload_only(&["overview", "filters"])
        .await
        .equals("filters.period", "7")
        .equals("overview.openIncidents", 0)
        .missing("communities")
        .missing("actions");
    Ok(())
}

#[laravel::test]
async fn platform_dashboard_aggregates_global_data_and_ignores_tenant_invitations(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().superadmin().create().await?;
    let mut inactive_user = User::factory().create().await?;
    update!((inactive_user) {is_active: false}).await?;
    let active = Organization::factory().create().await?;
    Organization::factory().inactive().create().await?;
    let now: Timestamp = laravel::now().into();
    let expiry = now.checked_add(laravel::time::Span::new().hours(24))?;
    for (email, organization_id, accepted) in [
        ("pending@example.test", None, None),
        ("accepted@example.test", None, Some(now)),
        ("tenant@example.test", Some(active.id), None),
    ] {
        create!(Invitation {
            organization_id: organization_id,
            inviter_id: admin.id,
            email: email,
            role: organization_id.map(|_| MembershipRole::Employee),
            token_digest: email,
            expires_at: expiry,
            accepted_at: accepted,
        })
        .await?;
    }
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Dashboard")
        .equals("totals.organizationsTotal", 2)
        .equals("totals.organizationsActive", 1)
        .equals("totals.organizationsInactive", 1)
        .equals("totals.usersTotal", 2)
        .equals("totals.usersActive", 1)
        .equals("totals.usersInactive", 1)
        .equals("totals.superadmins", 1)
        .equals("totals.invitationsPending", 1)
        .equals("totals.invitationsAccepted", 1)
        .has_count("registrations", 12)
        .equals("registrations.11.organizations", 2)
        .equals("registrations.11.users", 2)
        .has_count("activity", 5);
    Ok(())
}
