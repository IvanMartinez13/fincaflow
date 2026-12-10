use app::models::{MembershipRole, MembershipStatus, OrganizationMembership};
use laravel::model::update;
use laravel::testing::prelude::*;

#[laravel::test]
async fn member_lists_are_scoped_and_only_visible_to_owners_and_admins(app: Application) -> laravel::Result<()> {
    let mut owner = OrganizationMembership::factory()
        .role(MembershipRole::Owner)
        .create()
        .await?;
    owner
        .load((OrganizationMembership::organization, OrganizationMembership::user))
        .await?;
    let mut admin = OrganizationMembership::factory()
        .role(MembershipRole::Admin)
        .for_(OrganizationMembership::organization, &*owner.organization)
        .create()
        .await?;
    admin.load(OrganizationMembership::user).await?;
    let mut manager = OrganizationMembership::factory()
        .role(MembershipRole::Manager)
        .for_(OrganizationMembership::organization, &*owner.organization)
        .create()
        .await?;
    manager.load(OrganizationMembership::user).await?;
    OrganizationMembership::factory()
        .role(MembershipRole::Owner)
        .create()
        .await?;
    let path = format!("/organizations/{}/members", owner.organization.slug);
    let session = json!({ "active_organization_id": owner.organization_id });

    app.get(&path)
        .acting_as(&*owner.user)
        .with_session(session.clone())
        .await
        .assert_inertia()
        .component("Organizations/Members")
        .equals("organization.slug", &owner.organization.slug)
        .has_count("members.data", 3)
        .equals("members.data.0.email", &owner.user.email)
        .equals("members.data.1.email", &admin.user.email)
        .equals("members.data.2.email", &manager.user.email)
        .missing("members.data.0.password")
        .equals("canDeactivate", true);
    app.get(&path)
        .acting_as(&*admin.user)
        .with_session(session.clone())
        .await
        .assert_inertia()
        .equals("canDeactivate", false);
    app.get(&path)
        .acting_as(&*manager.user)
        .with_session(session.clone())
        .await
        .assert_forbidden();
    app.post(format!("{path}/{}/deactivation", manager.id))
        .acting_as(&*admin.user)
        .with_session(session)
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn an_owner_cannot_deactivate_a_membership_from_another_organization(app: Application) -> laravel::Result<()> {
    let mut owner = OrganizationMembership::factory()
        .role(MembershipRole::Owner)
        .create()
        .await?;
    owner
        .load((OrganizationMembership::organization, OrganizationMembership::user))
        .await?;
    let mut foreign = OrganizationMembership::factory()
        .role(MembershipRole::Owner)
        .create()
        .await?;
    foreign.load(OrganizationMembership::organization).await?;
    let session = json!({ "active_organization_id": owner.organization_id });

    for (slug, id) in [
        (&owner.organization.slug, foreign.id),
        (&foreign.organization.slug, foreign.id),
        (&owner.organization.slug, u64::MAX),
    ] {
        app.post(format!("/organizations/{slug}/members/{id}/deactivation"))
            .acting_as(&*owner.user)
            .with_session(session.clone())
            .await
            .assert_not_found();
    }

    let foreign = OrganizationMembership::find(foreign.id).await?.unwrap();
    assert_eq!(foreign.status, MembershipStatus::Active);

    Ok(())
}

#[laravel::test]
async fn deactivation_revokes_a_member_with_an_existing_session(app: Application) -> laravel::Result<()> {
    let mut owner = OrganizationMembership::factory()
        .role(MembershipRole::Owner)
        .create()
        .await?;
    owner
        .load((OrganizationMembership::organization, OrganizationMembership::user))
        .await?;
    let mut member = OrganizationMembership::factory()
        .role(MembershipRole::Admin)
        .for_(OrganizationMembership::organization, &*owner.organization)
        .create()
        .await?;
    member.load(OrganizationMembership::user).await?;
    let slug = &owner.organization.slug;
    let path = format!("/organizations/{slug}/members");
    let selection = app
        .post("/active-organization")
        .acting_as(&*member.user)
        .form([("slug", slug.as_str())])
        .await;
    selection.assert_session_has("active_organization_id", owner.organization_id);
    app.get(&path)
        .acting_as(&*member.user)
        .with_cookies_from(&selection)
        .await
        .assert_ok();

    app.post(format!("{path}/{}/deactivation", member.id))
        .acting_as(&*owner.user)
        .with_session(json!({ "active_organization_id": owner.organization_id }))
        .await
        .assert_redirect_to(&path);

    app.get(&path)
        .acting_as(&*member.user)
        .with_cookies_from(&selection)
        .await
        .assert_not_found()
        .assert_session_missing("active_organization_id");
    app.post("/active-organization")
        .acting_as(&*member.user)
        .form([("slug", slug.as_str())])
        .await
        .assert_not_found();
    app.get("/organizations")
        .acting_as(&*member.user)
        .await
        .assert_inertia()
        .has_count("organizations", 0);

    let member = OrganizationMembership::find(member.id).await?.unwrap();
    assert_eq!(member.status, MembershipStatus::Inactive);
    Ok(())
}

#[laravel::test]
async fn an_organization_must_keep_an_active_owner_of_its_own(app: Application) -> laravel::Result<()> {
    let mut owner = OrganizationMembership::factory()
        .role(MembershipRole::Owner)
        .create()
        .await?;
    owner
        .load((OrganizationMembership::organization, OrganizationMembership::user))
        .await?;
    let mut second_owner = OrganizationMembership::factory()
        .role(MembershipRole::Owner)
        .inactive()
        .for_(OrganizationMembership::organization, &*owner.organization)
        .create()
        .await?;
    OrganizationMembership::factory()
        .role(MembershipRole::Owner)
        .create()
        .await?;
    let members = format!("/organizations/{}/members", owner.organization.slug);
    let path = format!("{members}/{}/deactivation", owner.id);
    let session = json!({ "active_organization_id": owner.organization_id });

    app.post(&path)
        .acting_as(&*owner.user)
        .with_session(session.clone())
        .from(&members)
        .await
        .assert_redirect_to(&members)
        .assert_invalid_messages(&[(
            "membership",
            "La organización debe conservar al menos un titular activo.",
        )]);
    assert_eq!(
        OrganizationMembership::find(owner.id).await?.unwrap().status,
        MembershipStatus::Active
    );

    update!(second_owner {
        status: MembershipStatus::Active
    })
    .await?;
    app.post(&path)
        .acting_as(&*owner.user)
        .with_session(session)
        .await
        .assert_redirect_to("/dashboard")
        .assert_session_missing("active_organization_id");

    assert_eq!(
        OrganizationMembership::find(owner.id).await?.unwrap().status,
        MembershipStatus::Inactive
    );
    assert_eq!(
        OrganizationMembership::find(second_owner.id).await?.unwrap().status,
        MembershipStatus::Active
    );
    Ok(())
}

#[laravel::test]
async fn only_owners_can_change_team_roles_and_the_last_owner_cannot_be_demoted(
    app: Application,
) -> laravel::Result<()> {
    let mut owner = OrganizationMembership::factory()
        .role(MembershipRole::Owner)
        .create()
        .await?;
    owner
        .load((OrganizationMembership::organization, OrganizationMembership::user))
        .await?;
    let mut admin = OrganizationMembership::factory()
        .role(MembershipRole::Admin)
        .for_(OrganizationMembership::organization, &*owner.organization)
        .create()
        .await?;
    admin.load(OrganizationMembership::user).await?;
    let other = OrganizationMembership::factory()
        .role(MembershipRole::Owner)
        .create()
        .await?;
    let path = format!("/organizations/{}/members", owner.organization.slug);
    let session = json!({ "active_organization_id": owner.organization_id });

    app.patch(format!("{path}/{}", admin.id))
        .acting_as(&*admin.user)
        .with_session(session.clone())
        .form([("role", "owner"), ("status", "active")])
        .await
        .assert_forbidden();
    app.patch(format!("{path}/{}", other.id))
        .acting_as(&*owner.user)
        .with_session(session.clone())
        .form([("role", "employee"), ("status", "active")])
        .await
        .assert_not_found();
    app.patch(format!("{path}/{}", owner.id))
        .acting_as(&*owner.user)
        .with_session(session.clone())
        .form([("role", "admin"), ("status", "active")])
        .await
        .assert_invalid(&["membership"]);
    app.patch(format!("{path}/{}", admin.id))
        .acting_as(&*owner.user)
        .with_session(session.clone())
        .form([("role", "manager"), ("status", "inactive")])
        .await
        .assert_redirect_to(&path);
    app.get(format!("{path}?role=manager&status=inactive"))
        .acting_as(&*owner.user)
        .with_session(session.clone())
        .await
        .assert_inertia()
        .has_count("members.data", 1)
        .equals("members.data.0.role", "manager");
    app.patch(format!("{path}/{}", admin.id))
        .acting_as(&*owner.user)
        .with_session(session)
        .form([("role", "manager"), ("status", "active")])
        .await
        .assert_redirect_to(&path);
    assert_eq!(
        OrganizationMembership::find(admin.id).await?.unwrap().status,
        MembershipStatus::Active
    );
    Ok(())
}
