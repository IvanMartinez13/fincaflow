use app::models::{Community, CommunityStatus, MembershipRole, Organization, OrganizationMembership, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn organization_owner_can_create_and_filter_communities(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let organization = Organization::factory().create().await?;
    OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &owner)
        .for_(OrganizationMembership::organization, &organization)
        .role(MembershipRole::Owner)
        .create()
        .await?;
    let selection = app
        .post("/active-organization")
        .acting_as(&owner)
        .form([("slug", organization.slug.as_str())])
        .await;
    selection.assert_redirect_to("/dashboard");
    let fields = [
        ("name", "Comunidad Sol"),
        ("code", "SOL"),
        ("address", "Calle Sol"),
        ("postal_code", "28001"),
        ("city", "Madrid"),
        ("province", "Madrid"),
        ("country", "España"),
    ];
    app.post("/communities")
        .acting_as(&owner)
        .with_cookies_from(&selection)
        .form(fields)
        .await
        .assert_redirect();
    app.post("/communities")
        .acting_as(&owner)
        .with_cookies_from(&selection)
        .form(fields)
        .await
        .assert_invalid(&["code"]);
    app.get("/communities?q=Sol")
        .acting_as(&owner)
        .with_cookies_from(&selection)
        .await
        .assert_inertia()
        .component("Communities/Index")
        .equals("counts.total", 1)
        .has_count("communities.data", 1);
    app.get("/dashboard")
        .acting_as(&owner)
        .with_cookies_from(&selection)
        .await
        .assert_inertia()
        .equals("communityCount", 1);
    Ok(())
}

#[laravel::test]
async fn employee_only_sees_assigned_communities_and_cannot_edit(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let organization = Organization::factory().create().await?;
    OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &user)
        .for_(OrganizationMembership::organization, &organization)
        .role(MembershipRole::Employee)
        .create()
        .await?;
    let community = Community::factory()
        .for_(Community::organization, &organization)
        .create()
        .await?;
    let selection = app
        .post("/active-organization")
        .acting_as(&user)
        .form([("slug", organization.slug.as_str())])
        .await;
    app.get("/communities")
        .acting_as(&user)
        .with_cookies_from(&selection)
        .await
        .assert_inertia()
        .equals("counts.total", 0);
    app.get(format!("/communities/{}", community.id))
        .acting_as(&user)
        .with_cookies_from(&selection)
        .await
        .assert_not_found();
    app.get("/communities/create")
        .acting_as(&user)
        .with_cookies_from(&selection)
        .await
        .assert_forbidden();
    assert_eq!(community.status, CommunityStatus::Active);
    Ok(())
}

#[laravel::test]
async fn assignments_and_status_changes_are_scoped_to_the_active_organization(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let manager = User::factory().create().await?;
    let organization = Organization::factory().create().await?;
    let other = Organization::factory().create().await?;
    OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &owner)
        .for_(OrganizationMembership::organization, &organization)
        .role(MembershipRole::Owner)
        .create()
        .await?;
    let manager_membership = OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &manager)
        .for_(OrganizationMembership::organization, &organization)
        .role(MembershipRole::Manager)
        .create()
        .await?;
    let foreign_membership = OrganizationMembership::factory()
        .for_(OrganizationMembership::organization, &other)
        .create()
        .await?;
    let community = Community::factory()
        .for_(Community::organization, &organization)
        .create()
        .await?;
    let foreign_community = Community::factory()
        .for_(Community::organization, &other)
        .create()
        .await?;
    let owner_session = app
        .post("/active-organization")
        .acting_as(&owner)
        .form([("slug", organization.slug.as_str())])
        .await;
    let manager_session = app
        .post("/active-organization")
        .acting_as(&manager)
        .form([("slug", organization.slug.as_str())])
        .await;
    let assignment = format!("/communities/{}/members/{}", community.id, manager_membership.id);
    app.post(format!(
        "/communities/{}/members/{}",
        community.id, foreign_membership.id
    ))
    .acting_as(&owner)
    .with_cookies_from(&owner_session)
    .await
    .assert_not_found();
    app.post(format!(
        "/communities/{}/members/{}",
        foreign_community.id, manager_membership.id
    ))
    .acting_as(&owner)
    .with_cookies_from(&owner_session)
    .await
    .assert_not_found();
    app.post(&assignment)
        .acting_as(&owner)
        .with_cookies_from(&owner_session)
        .await
        .assert_redirect();
    app.post(&assignment)
        .acting_as(&owner)
        .with_cookies_from(&owner_session)
        .await
        .assert_redirect();
    app.assert_database_count("community_assignments", 1).await;
    app.get(format!("/communities/{}", community.id))
        .acting_as(&manager)
        .with_cookies_from(&manager_session)
        .await
        .assert_inertia()
        .has_count("members", 1);
    app.get(format!("/communities/{}/edit", community.id))
        .acting_as(&manager)
        .with_cookies_from(&manager_session)
        .await
        .assert_inertia()
        .component("Communities/Form");
    app.patch(format!("/communities/{}/status", community.id))
        .acting_as(&manager)
        .with_cookies_from(&manager_session)
        .form([("status", "archived")])
        .await
        .assert_forbidden();
    app.patch(format!("/communities/{}/status", community.id))
        .acting_as(&owner)
        .with_cookies_from(&owner_session)
        .form([("status", "archived")])
        .await
        .assert_redirect();
    assert_eq!(
        Community::find(community.id).await?.unwrap().status,
        CommunityStatus::Archived
    );
    app.delete(&assignment)
        .acting_as(&owner)
        .with_cookies_from(&owner_session)
        .await
        .assert_redirect();
    app.get(format!("/communities/{}", community.id))
        .acting_as(&manager)
        .with_cookies_from(&manager_session)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn forms_validate_tax_identifiers_and_management_dates(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let organization = Organization::factory().create().await?;
    OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &owner)
        .for_(OrganizationMembership::organization, &organization)
        .role(MembershipRole::Owner)
        .create()
        .await?;
    let selection = app
        .post("/active-organization")
        .acting_as(&owner)
        .form([("slug", organization.slug.as_str())])
        .await;
    app.post("/communities")
        .acting_as(&owner)
        .with_cookies_from(&selection)
        .form([
            ("name", ""),
            ("code", ""),
            ("address", ""),
            ("postal_code", ""),
            ("city", ""),
            ("province", ""),
            ("country", ""),
        ])
        .await
        .assert_invalid(&["name", "code", "address"]);
    let fields = [
        ("name", "Comunidad Sol"),
        ("code", "SOL"),
        ("address", "Calle Sol"),
        ("postal_code", "28001"),
        ("city", "Madrid"),
        ("province", "Madrid"),
        ("country", "España"),
        ("tax_id", "H12345678"),
    ];
    app.post("/communities")
        .acting_as(&owner)
        .with_cookies_from(&selection)
        .form(fields)
        .await
        .assert_invalid(&["tax_id"]);
    let dates = [
        ("name", "Comunidad Sol"),
        ("code", "SOL"),
        ("address", "Calle Sol"),
        ("postal_code", "28001"),
        ("city", "Madrid"),
        ("province", "Madrid"),
        ("country", "España"),
        ("management_start_date", "2026-03-01"),
        ("management_end_date", "2026-02-01"),
    ];
    app.post("/communities")
        .acting_as(&owner)
        .with_cookies_from(&selection)
        .form(dates)
        .await
        .assert_invalid(&["management_end_date"]);
    Ok(())
}

#[laravel::test]
async fn listing_searches_filters_sorts_and_paginates_within_the_organization(app: Application) -> laravel::Result<()> {
    use laravel::model::create;
    let owner = User::factory().create().await?;
    let organization = Organization::factory().create().await?;
    OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &owner)
        .for_(OrganizationMembership::organization, &organization)
        .role(MembershipRole::Owner)
        .create()
        .await?;
    let selection = app
        .post("/active-organization")
        .acting_as(&owner)
        .form([("slug", organization.slug.as_str())])
        .await;
    for i in 0..27 {
        create!(Community::factory() { organization_id: organization.id, name: format!("Edificio {i:02}"), code: format!("REF-{i:02}"), city: "Madrid" }).await?;
    }
    create!(Community::factory() { organization_id: organization.id, name: "Zaragoza", code: "BUSCAR", city: "Zaragoza", address: "Plaza Luna", tax_id: "H12345674", status: CommunityStatus::Archived }).await?;
    let foreign = Organization::factory().create().await?;
    create!(Community::factory() { organization_id: foreign.id, name: "Extranjera" }).await?;
    app.get("/communities?city=Madrid&sort=name_desc")
        .acting_as(&owner)
        .with_cookies_from(&selection)
        .await
        .assert_inertia()
        .equals("counts.total", 28)
        .has_count("communities.data", 25)
        .equals("communities.data.0.name", "Edificio 26")
        .equals("filters.city", "Madrid");
    app.get("/communities?city=Madrid&sort=name_desc&page=2")
        .acting_as(&owner)
        .with_cookies_from(&selection)
        .await
        .assert_inertia()
        .has_count("communities.data", 2)
        .equals("communities.data.0.name", "Edificio 01");
    for q in ["BUSCAR", "H12345674", "Luna", "Zaragoza"] {
        app.get(format!("/communities?q={q}&status=archived&city=Zaragoza"))
            .acting_as(&owner)
            .with_cookies_from(&selection)
            .await
            .assert_inertia()
            .has_count("communities.data", 1)
            .equals("communities.data.0.name", "Zaragoza");
    }
    app.get("/communities?q=Extranjera")
        .acting_as(&owner)
        .with_cookies_from(&selection)
        .await
        .assert_inertia()
        .has_count("communities.data", 0);
    Ok(())
}

#[laravel::test]
async fn roles_control_access_and_management_of_assigned_communities(app: Application) -> laravel::Result<()> {
    let organization = Organization::factory().create().await?;
    let owner = User::factory().create().await?;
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
    let other = Community::factory()
        .for_(Community::organization, &organization)
        .create()
        .await?;
    let owner_session = app
        .post("/active-organization")
        .acting_as(&owner)
        .form([("slug", organization.slug.as_str())])
        .await;
    for role in [
        MembershipRole::Owner,
        MembershipRole::Admin,
        MembershipRole::Manager,
        MembershipRole::Employee,
    ] {
        let user = User::factory().create().await?;
        let member = OrganizationMembership::factory()
            .for_(OrganizationMembership::user, &user)
            .for_(OrganizationMembership::organization, &organization)
            .role(role)
            .create()
            .await?;
        app.post(format!("/communities/{}/members/{}", community.id, member.id))
            .acting_as(&owner)
            .with_cookies_from(&owner_session)
            .await
            .assert_redirect();
        let session = app
            .post("/active-organization")
            .acting_as(&user)
            .form([("slug", organization.slug.as_str())])
            .await;
        let privileged = matches!(role, MembershipRole::Owner | MembershipRole::Admin);
        app.get(format!("/communities/{}", community.id))
            .acting_as(&user)
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .equals("canManage", privileged);
        let list = app
            .get("/communities")
            .acting_as(&user)
            .with_cookies_from(&session)
            .await;
        list.assert_inertia()
            .equals("counts.total", if privileged { 2 } else { 1 });
        app.get("/dashboard")
            .acting_as(&user)
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .equals("communityCount", if privileged { 2 } else { 1 });
        let unassigned = app
            .get(format!("/communities/{}", other.id))
            .acting_as(&user)
            .with_cookies_from(&session)
            .await;
        if privileged {
            unassigned.assert_ok();
        } else {
            unassigned.assert_not_found();
        }
        let edit = app
            .get(format!("/communities/{}/edit", community.id))
            .acting_as(&user)
            .with_cookies_from(&session)
            .await;
        if role == MembershipRole::Employee {
            edit.assert_forbidden();
        } else {
            edit.assert_ok();
        }
        let create = app
            .get("/communities/create")
            .acting_as(&user)
            .with_cookies_from(&session)
            .await;
        if privileged {
            create.assert_ok();
        } else {
            create.assert_forbidden();
        }
        let change = app
            .patch(format!("/communities/{}/status", community.id))
            .acting_as(&user)
            .with_cookies_from(&session)
            .form([("status", "active")])
            .await;
        if privileged {
            change.assert_redirect();
        } else {
            change.assert_forbidden();
        }
        let assign = app
            .post(format!("/communities/{}/members/{}", community.id, member.id))
            .acting_as(&user)
            .with_cookies_from(&session)
            .await;
        if privileged {
            assign.assert_redirect();
        } else {
            assign.assert_forbidden();
        }
    }
    Ok(())
}

#[laravel::test]
async fn inactive_members_cannot_be_assigned_or_access_communities(app: Application) -> laravel::Result<()> {
    use laravel::model::update;
    let organization = Organization::factory().create().await?;
    let owner = User::factory().create().await?;
    OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &owner)
        .for_(OrganizationMembership::organization, &organization)
        .role(MembershipRole::Owner)
        .create()
        .await?;
    let user = User::factory().create().await?;
    let mut member = OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &user)
        .for_(OrganizationMembership::organization, &organization)
        .create()
        .await?;
    let community = Community::factory()
        .for_(Community::organization, &organization)
        .create()
        .await?;
    let owner_session = app
        .post("/active-organization")
        .acting_as(&owner)
        .form([("slug", organization.slug.as_str())])
        .await;
    let session = app
        .post("/active-organization")
        .acting_as(&user)
        .form([("slug", organization.slug.as_str())])
        .await;
    let path = format!("/communities/{}/members/{}", community.id, member.id);
    app.post(&path)
        .acting_as(&owner)
        .with_cookies_from(&owner_session)
        .await
        .assert_redirect();
    update!(member {
        status: app::models::MembershipStatus::Inactive
    })
    .await?;
    app.get(format!("/communities/{}", community.id))
        .acting_as(&user)
        .with_cookies_from(&session)
        .await
        .assert_not_found();
    app.delete(&path)
        .acting_as(&owner)
        .with_cookies_from(&owner_session)
        .await
        .assert_redirect();
    app.post(&path)
        .acting_as(&owner)
        .with_cookies_from(&owner_session)
        .await
        .assert_not_found();
    app.assert_database_count("community_assignments", 0).await;
    Ok(())
}

#[laravel::test]
async fn owners_archive_and_restore_without_deleting_the_community(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let organization = Organization::factory().create().await?;
    OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &user)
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
        .acting_as(&user)
        .form([("slug", organization.slug.as_str())])
        .await;
    for (status, expected) in [
        ("inactive", CommunityStatus::Inactive),
        ("active", CommunityStatus::Active),
        ("archived", CommunityStatus::Archived),
        ("active", CommunityStatus::Active),
    ] {
        app.patch(format!("/communities/{}/status", community.id))
            .acting_as(&user)
            .with_cookies_from(&session)
            .form([("status", status)])
            .await
            .assert_redirect();
        assert_eq!(Community::find(community.id).await?.unwrap().status, expected);
    }
    app.assert_database_count("communities", 1).await;
    Ok(())
}

#[laravel::test]
async fn postgres_enforces_community_and_assignment_integrity(app: Application) -> laravel::Result<()> {
    use app::models::CommunityAssignment;
    use laravel::{db, model::create};
    let organization = Organization::factory().create().await?;
    let other = Organization::factory().create().await?;
    let member = OrganizationMembership::factory()
        .for_(OrganizationMembership::organization, &organization)
        .create()
        .await?;
    let foreign_member = OrganizationMembership::factory()
        .for_(OrganizationMembership::organization, &other)
        .create()
        .await?;
    let community = create!(Community::factory() { organization_id: organization.id, code: "COMPARTIDA" }).await?;
    create!(Community::factory() { organization_id: other.id, code: "COMPARTIDA" }).await?;
    let duplicate = create!(Community::factory() { organization_id: organization.id, code: "COMPARTIDA" })
        .await
        .unwrap_err();
    assert!(db::is_unique_violation(&duplicate));
    create!(CommunityAssignment {
        organization_id: organization.id,
        community_id: community.id,
        organization_membership_id: member.id
    })
    .await?;
    let duplicate = create!(CommunityAssignment {
        organization_id: organization.id,
        community_id: community.id,
        organization_membership_id: member.id
    })
    .await
    .unwrap_err();
    assert!(db::is_unique_violation(&duplicate));
    let foreign = create!(CommunityAssignment {
        organization_id: organization.id,
        community_id: community.id,
        organization_membership_id: foreign_member.id
    })
    .await
    .unwrap_err();
    assert!(db::is_foreign_key_violation(&foreign));
    app.assert_database_count("community_assignments", 1).await;
    Ok(())
}

#[laravel::test]
async fn concurrent_assignment_requests_do_not_create_duplicates(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let organization = Organization::factory().create().await?;
    OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &owner)
        .for_(OrganizationMembership::organization, &organization)
        .role(MembershipRole::Owner)
        .create()
        .await?;
    let member = OrganizationMembership::factory()
        .for_(OrganizationMembership::organization, &organization)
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
    let path = format!("/communities/{}/members/{}", community.id, member.id);
    let (first, second) = tokio::join!(
        app.post(&path).acting_as(&owner).with_cookies_from(&session),
        app.post(&path).acting_as(&owner).with_cookies_from(&session),
    );
    first.assert_redirect();
    second.assert_redirect();
    app.assert_database_count("community_assignments", 1).await;
    Ok(())
}

#[laravel::test]
async fn foreign_community_ids_cannot_be_read_modified_or_assigned(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let organization = Organization::factory().create().await?;
    let foreign_org = Organization::factory().create().await?;
    OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &owner)
        .for_(OrganizationMembership::organization, &organization)
        .role(MembershipRole::Owner)
        .create()
        .await?;
    let member = OrganizationMembership::factory()
        .for_(OrganizationMembership::organization, &organization)
        .create()
        .await?;
    let foreign = Community::factory()
        .for_(Community::organization, &foreign_org)
        .create()
        .await?;
    let session = app
        .post("/active-organization")
        .acting_as(&owner)
        .form([("slug", organization.slug.as_str())])
        .await;
    let url = format!("/communities/{}", foreign.id);
    app.get(&url)
        .acting_as(&owner)
        .with_cookies_from(&session)
        .await
        .assert_not_found();
    app.get(format!("{url}/edit"))
        .acting_as(&owner)
        .with_cookies_from(&session)
        .await
        .assert_not_found();
    app.patch(&url)
        .acting_as(&owner)
        .with_cookies_from(&session)
        .form([
            ("name", "Manipulada"),
            ("code", "X"),
            ("address", "Calle 1"),
            ("postal_code", "28001"),
            ("city", "Madrid"),
            ("province", "Madrid"),
            ("country", "España"),
        ])
        .await
        .assert_not_found();
    app.patch(format!("{url}/status"))
        .acting_as(&owner)
        .with_cookies_from(&session)
        .form([("status", "archived")])
        .await
        .assert_not_found();
    app.post(format!("{url}/members/{}", member.id))
        .acting_as(&owner)
        .with_cookies_from(&session)
        .await
        .assert_not_found();
    app.delete(format!("{url}/members/{}", member.id))
        .acting_as(&owner)
        .with_cookies_from(&session)
        .await
        .assert_not_found();
    let persisted = Community::find(foreign.id).await?.unwrap();
    assert_eq!(persisted.name, foreign.name);
    assert_eq!(persisted.status, CommunityStatus::Active);
    app.assert_database_count("community_assignments", 0).await;
    Ok(())
}
