use app::mail::IncidentAssigned;
use app::models::{
    Community, CommunityAssignment, Incident, IncidentActivity, IncidentStatus, MembershipRole, MembershipStatus,
    Organization, OrganizationMembership, User,
};
use laravel::testing::prelude::*;
use laravel::{
    mail,
    model::{create, update},
};

async fn context(
    app: &Application,
) -> laravel::Result<(User, Organization, Community, laravel::testing::TestResponse)> {
    let owner = User::factory().create().await?;
    let organization = Organization::factory().create().await?;
    OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &owner)
        .for_(OrganizationMembership::organization, &organization)
        .role(MembershipRole::Owner)
        .create()
        .await?;
    let community = Community::factory()
        .for_(Community::organization, &organization)
        .create()
        .await?;
    let session = app
        .post("/active-organization")
        .acting_as(&owner)
        .form([("slug", organization.slug.as_str())])
        .await;
    Ok((owner, organization, community, session))
}

fn incident_form(community: &Community, title: &str) -> [(&'static str, String); 6] {
    [
        ("community_id", community.id.to_string()),
        ("title", title.into()),
        ("description", "Descripción de prueba de la incidencia".into()),
        ("category", "maintenance".into()),
        ("priority", "high".into()),
        ("due_date", "".into()),
    ]
}

#[laravel::test]
async fn incidents_create_filter_status_and_activity_are_consistent(app: Application) -> laravel::Result<()> {
    let (owner, _, community, session) = context(&app).await?;
    app.post("/incidents")
        .acting_as(&owner)
        .with_cookies_from(&session)
        .form(incident_form(&community, "Fuga en el portal"))
        .await
        .assert_redirect();
    let incident = Incident::query().first().await?.unwrap();
    assert!(incident.reference.starts_with("INC-"));
    app.get("/incidents?q=Fuga&status=open&priority=high")
        .acting_as(&owner)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Incidents/Index")
        .equals("counts.total", 1)
        .has_count("incidents.data", 1);
    app.get(format!(
        "/incidents?community_id={}&category=maintenance&sort=oldest",
        community.id
    ))
    .acting_as(&owner)
    .with_cookies_from(&session)
    .await
    .assert_inertia()
    .has_count("incidents.data", 1)
    .equals("filters.category", "maintenance");
    app.patch(format!("/incidents/{}", incident.id))
        .acting_as(&owner)
        .with_cookies_from(&session)
        .form(incident_form(&community, "Fuga reparada"))
        .await
        .assert_redirect();
    assert_eq!(Incident::find(incident.id).await?.unwrap().title, "Fuga reparada");
    app.patch(format!("/incidents/{}/status", incident.id))
        .acting_as(&owner)
        .with_cookies_from(&session)
        .form([("status", "resolved")])
        .await
        .assert_redirect();
    let incident = Incident::find(incident.id).await?.unwrap();
    assert_eq!(incident.status, IncidentStatus::Resolved);
    assert!(incident.resolved_at.is_some());
    assert!(incident.closed_at.is_none());
    app.patch(format!("/incidents/{}/status", incident.id))
        .acting_as(&owner)
        .with_cookies_from(&session)
        .form([("status", "open")])
        .await
        .assert_redirect();
    let reopened = Incident::find(incident.id).await?.unwrap();
    assert_eq!(reopened.status, IncidentStatus::Open);
    assert!(reopened.resolved_at.is_none());
    app.post(format!("/incidents/{}/comments", incident.id))
        .acting_as(&owner)
        .with_cookies_from(&session)
        .form([("body", "Se ha revisado el aviso")])
        .await
        .assert_redirect();
    assert!(
        IncidentActivity::query()
            .filter(IncidentActivity::incident_id.eq(incident.id))
            .count()
            .await?
            >= 4
    );
    Ok(())
}

#[laravel::test]
async fn incident_employee_scope_and_manager_assignment_permissions(app: Application) -> laravel::Result<()> {
    let (owner, organization, community, owner_session) = context(&app).await?;
    let worker = User::factory().create().await?;
    let worker_membership = OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &worker)
        .for_(OrganizationMembership::organization, &organization)
        .role(MembershipRole::Employee)
        .create()
        .await?;
    create!(CommunityAssignment {
        organization_id: organization.id,
        community_id: community.id,
        organization_membership_id: worker_membership.id
    })
    .await?;
    app.post("/incidents")
        .acting_as(&owner)
        .with_cookies_from(&owner_session)
        .form(incident_form(&community, "Puerta averiada"))
        .await
        .assert_redirect();
    let incident = Incident::query().first().await?.unwrap();
    let worker_session = app
        .post("/active-organization")
        .acting_as(&worker)
        .form([("slug", organization.slug.as_str())])
        .await;
    app.get(format!("/incidents/{}", incident.id))
        .acting_as(&worker)
        .with_cookies_from(&worker_session)
        .await
        .assert_inertia()
        .component("Incidents/Show");
    app.post(format!("/incidents/{}/comments", incident.id))
        .acting_as(&worker)
        .with_cookies_from(&worker_session)
        .form([("body", "Avisado al equipo")])
        .await
        .assert_redirect();
    app.patch(format!("/incidents/{}/status", incident.id))
        .acting_as(&worker)
        .with_cookies_from(&worker_session)
        .form([("status", "closed")])
        .await
        .assert_forbidden();
    app.patch(format!("/incidents/{}/assignment", incident.id))
        .acting_as(&worker)
        .with_cookies_from(&worker_session)
        .form([("assigned_membership_id", worker_membership.id.to_string())])
        .await
        .assert_forbidden();
    let other_org = Organization::factory().create().await?;
    let outsider = User::factory().create().await?;
    OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &outsider)
        .for_(OrganizationMembership::organization, &other_org)
        .role(MembershipRole::Owner)
        .create()
        .await?;
    let outsider_session = app
        .post("/active-organization")
        .acting_as(&outsider)
        .form([("slug", other_org.slug.as_str())])
        .await;
    app.get(format!("/incidents/{}", incident.id))
        .acting_as(&outsider)
        .with_cookies_from(&outsider_session)
        .await
        .assert_not_found();
    let platform_admin = User::factory().superadmin().create().await?;
    app.get("/incidents")
        .acting_as(&platform_admin)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn incident_validation_rejects_invalid_values_and_property_from_another_community(
    app: Application,
) -> laravel::Result<()> {
    let (owner, organization, community, session) = context(&app).await?;
    let foreign_community = Community::factory()
        .for_(Community::organization, &organization)
        .create()
        .await?;
    let property = app
        .post("/properties")
        .acting_as(&owner)
        .with_cookies_from(&session)
        .form([
            ("community_id", foreign_community.id.to_string()),
            ("reference", "OUT-1".into()),
            ("property_type", "residential".into()),
        ])
        .await;
    property.assert_redirect();
    let property_id = app::models::Property::query().first().await?.unwrap().id;
    let mut invalid = incident_form(&community, "Incidencia inválida").to_vec();
    invalid.push(("property_id", property_id.to_string()));
    app.post("/incidents")
        .acting_as(&owner)
        .with_cookies_from(&session)
        .form(invalid)
        .await
        .assert_invalid(&["property_id"]);
    let mut invalid_priority = incident_form(&community, "Incidencia inválida").to_vec();
    invalid_priority[4].1 = "critical".into();
    app.post("/incidents")
        .acting_as(&owner)
        .with_cookies_from(&session)
        .form(invalid_priority)
        .await
        .assert_invalid(&["priority"]);
    Ok(())
}

#[laravel::test]
async fn assigning_incident_queues_only_when_the_responsible_changes(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let (owner, organization, community, session) = context(&app).await?;
    let worker = User::factory().create().await?;
    let worker_membership = OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &worker)
        .for_(OrganizationMembership::organization, &organization)
        .role(MembershipRole::Employee)
        .create()
        .await?;
    create!(CommunityAssignment {
        organization_id: organization.id,
        community_id: community.id,
        organization_membership_id: worker_membership.id
    })
    .await?;
    let mut fields = incident_form(&community, "Luz del rellano").to_vec();
    fields.push(("assigned_membership_id", worker_membership.id.to_string()));
    app.post("/incidents")
        .acting_as(&owner)
        .with_cookies_from(&session)
        .form(fields)
        .await
        .assert_redirect();
    mail.assert_queued_times::<IncidentAssigned>(1);
    let incident = Incident::query().first().await?.unwrap();
    app.get(format!("/incidents?assigned_membership_id={}", worker_membership.id))
        .acting_as(&owner)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .has_count("incidents.data", 1);
    app.patch(format!("/incidents/{}/assignment", incident.id))
        .acting_as(&owner)
        .with_cookies_from(&session)
        .form([("assigned_membership_id", worker_membership.id.to_string())])
        .await
        .assert_redirect();
    mail.assert_queued_times::<IncidentAssigned>(1);
    app.patch(format!("/incidents/{}/assignment", incident.id))
        .acting_as(&owner)
        .with_cookies_from(&session)
        .form([("assigned_membership_id", "")])
        .await
        .assert_redirect();
    app.patch(format!("/incidents/{}/assignment", incident.id))
        .acting_as(&owner)
        .with_cookies_from(&session)
        .form([("assigned_membership_id", worker_membership.id.to_string())])
        .await
        .assert_redirect();
    mail.assert_queued_times::<IncidentAssigned>(2);
    let inactive_worker = User::factory().create().await?;
    let mut inactive_membership = OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &inactive_worker)
        .for_(OrganizationMembership::organization, &organization)
        .role(MembershipRole::Employee)
        .create()
        .await?;
    create!(CommunityAssignment {
        organization_id: organization.id,
        community_id: community.id,
        organization_membership_id: inactive_membership.id
    })
    .await?;
    update!(inactive_membership {
        status: MembershipStatus::Inactive
    })
    .await?;
    app.patch(format!("/incidents/{}/assignment", incident.id))
        .acting_as(&owner)
        .with_cookies_from(&session)
        .form([("assigned_membership_id", inactive_membership.id.to_string())])
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn incident_listing_is_paginated(app: Application) -> laravel::Result<()> {
    let (owner, _, community, session) = context(&app).await?;
    for index in 0..27 {
        app.post("/incidents")
            .acting_as(&owner)
            .with_cookies_from(&session)
            .form(incident_form(&community, &format!("Aviso {index}")))
            .await
            .assert_redirect();
    }
    app.get("/incidents")
        .acting_as(&owner)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Incidents/Index")
        .has_count("incidents.data", 25);
    Ok(())
}

#[laravel::test]
async fn manager_can_manage_only_assigned_community_incidents_and_admin_can_manage_org_incidents(
    app: Application,
) -> laravel::Result<()> {
    let (owner, organization, community, owner_session) = context(&app).await?;
    let other_community = Community::factory()
        .for_(Community::organization, &organization)
        .create()
        .await?;
    let manager = User::factory().create().await?;
    let manager_membership = OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &manager)
        .for_(OrganizationMembership::organization, &organization)
        .role(MembershipRole::Manager)
        .create()
        .await?;
    create!(CommunityAssignment {
        organization_id: organization.id,
        community_id: community.id,
        organization_membership_id: manager_membership.id
    })
    .await?;
    for (target, title) in [
        (&community, "Incidencia asignada"),
        (&other_community, "Incidencia ajena"),
    ] {
        app.post("/incidents")
            .acting_as(&owner)
            .with_cookies_from(&owner_session)
            .form(incident_form(target, title))
            .await
            .assert_redirect();
    }
    let manager_session = app
        .post("/active-organization")
        .acting_as(&manager)
        .form([("slug", organization.slug.as_str())])
        .await;
    let visible_id = Incident::query()
        .filter(Incident::community_id.eq(community.id))
        .first()
        .await?
        .unwrap()
        .id;
    let hidden_id = Incident::query()
        .filter(Incident::community_id.eq(other_community.id))
        .first()
        .await?
        .unwrap()
        .id;
    app.get("/incidents")
        .acting_as(&manager)
        .with_cookies_from(&manager_session)
        .await
        .assert_inertia()
        .equals("counts.total", 1)
        .has_count("incidents.data", 1);
    app.patch(format!("/incidents/{visible_id}/status"))
        .acting_as(&manager)
        .with_cookies_from(&manager_session)
        .form([("status", "pending")])
        .await
        .assert_redirect();
    app.get(format!("/incidents/{hidden_id}"))
        .acting_as(&manager)
        .with_cookies_from(&manager_session)
        .await
        .assert_not_found();
    let admin = User::factory().create().await?;
    OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &admin)
        .for_(OrganizationMembership::organization, &organization)
        .role(MembershipRole::Admin)
        .create()
        .await?;
    let admin_session = app
        .post("/active-organization")
        .acting_as(&admin)
        .form([("slug", organization.slug.as_str())])
        .await;
    app.get(format!("/incidents/{hidden_id}"))
        .acting_as(&admin)
        .with_cookies_from(&admin_session)
        .await
        .assert_inertia()
        .component("Incidents/Show");
    Ok(())
}

#[laravel::test]
async fn concurrent_incident_creations_receive_distinct_references(app: Application) -> laravel::Result<()> {
    let (owner, _, community, session) = context(&app).await?;
    let (left, right) = tokio::join!(
        app.post("/incidents")
            .acting_as(&owner)
            .with_cookies_from(&session)
            .form(incident_form(&community, "Aviso paralelo A")),
        app.post("/incidents")
            .acting_as(&owner)
            .with_cookies_from(&session)
            .form(incident_form(&community, "Aviso paralelo B")),
    );
    left.assert_redirect();
    right.assert_redirect();
    let rows = Incident::query().get().await?;
    assert_eq!(rows.len(), 2);
    assert_ne!(rows[0].reference, rows[1].reference);
    Ok(())
}
