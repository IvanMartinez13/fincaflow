use app::models::{MembershipRole, Organization, OrganizationMembership, User};
use laravel::model::update;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_select_and_switch_organizations_with_their_own_role_in_each(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let first = Organization::factory().create().await?;
    let second = Organization::factory().create().await?;
    OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &user)
        .for_(OrganizationMembership::organization, &first)
        .role(MembershipRole::Owner)
        .create()
        .await?;
    OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &user)
        .for_(OrganizationMembership::organization, &second)
        .role(MembershipRole::Employee)
        .create()
        .await?;
    OrganizationMembership::factory().create().await?;
    OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &user)
        .inactive()
        .create()
        .await?;
    let inactive = Organization::factory().inactive().create().await?;
    OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &user)
        .for_(OrganizationMembership::organization, &inactive)
        .create()
        .await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    login.assert_authenticated_as(&user).assert_redirect_to("/dashboard");
    app.get("/dashboard")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/organizations");
    app.get("/organizations")
        .with_cookies_from(&login)
        .await
        .assert_inertia()
        .component("Organizations/Select")
        .has_count("organizations", 2)
        .equals("organizations.0.slug", &first.slug)
        .equals("organizations.0.role", "owner")
        .equals("organizations.1.slug", &second.slug)
        .equals("organizations.1.role", "employee")
        .has_count("workspace.organizations", 2)
        .equals("workspace.active", ())
        .equals("workspace.canViewMembers", false);

    let selection = app
        .post("/active-organization")
        .with_cookies_from(&login)
        .form([("slug", first.slug.as_str())])
        .await;
    selection
        .assert_redirect_to("/dashboard")
        .assert_session_has("active_organization_id", first.id);
    app.get("/dashboard")
        .with_cookies_from(&selection)
        .await
        .assert_inertia()
        .component("Dashboard")
        .equals("organization.name", &first.name)
        .equals("organization.slug", &first.slug)
        .equals("organization.role", "owner")
        .equals("organization.canViewMembers", true)
        .equals("workspace.active.slug", &first.slug)
        .equals("workspace.canViewMembers", true);
    app.get("/organizations")
        .with_cookies_from(&selection)
        .await
        .assert_inertia()
        .equals("activeSlug", &first.slug);

    let selection = app
        .post("/active-organization")
        .with_cookies_from(&selection)
        .form([("slug", second.slug.as_str())])
        .await;
    selection
        .assert_redirect_to("/dashboard")
        .assert_session_has("active_organization_id", second.id);
    app.get("/dashboard")
        .with_cookies_from(&selection)
        .await
        .assert_inertia()
        .equals("organization.slug", &second.slug)
        .equals("organization.role", "employee")
        .equals("organization.canViewMembers", false)
        .equals("workspace.active.slug", &second.slug)
        .equals("workspace.canViewMembers", false);
    app.get(format!("/organizations/{}/members", first.slug))
        .with_cookies_from(&selection)
        .await
        .assert_not_found();

    Ok(())
}

#[laravel::test]
async fn guests_are_redirected_and_users_without_memberships_see_an_empty_state(
    app: Application,
) -> laravel::Result<()> {
    app.get("/organizations").await.assert_redirect_to("/login");
    app.post("/active-organization").await.assert_redirect_to("/login");
    app.get("/organizations/example/members")
        .await
        .assert_redirect_to("/login");

    let user = User::factory().create().await?;
    app.get("/organizations")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Organizations/Select")
        .has_count("organizations", 0);
    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Dashboard")
        .equals("organization", ());

    Ok(())
}

#[laravel::test]
async fn a_foreign_organization_cannot_be_selected_even_with_its_id_in_session(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let foreign = Organization::factory().create().await?;
    let id = foreign.id.to_string();
    app.post("/active-organization")
        .acting_as(&user)
        .from("/organizations")
        .form([("slug", ""), ("organization_id", id.as_str())])
        .await
        .assert_invalid(&["slug"]);
    app.post("/active-organization")
        .acting_as(&user)
        .form([("slug", foreign.slug.as_str())])
        .await
        .assert_not_found()
        .assert_session_missing("active_organization_id");

    app.get(format!("/organizations/{}/members", foreign.slug))
        .acting_as(&user)
        .with_session(json!({ "active_organization_id": foreign.id }))
        .await
        .assert_not_found()
        .assert_session_missing("active_organization_id");
    app.get("/dashboard")
        .acting_as(&user)
        .with_session(json!({ "active_organization_id": u64::MAX }))
        .await
        .assert_ok()
        .assert_session_missing("active_organization_id");

    Ok(())
}

#[laravel::test]
async fn an_inactive_organization_invalidates_an_existing_selection(app: Application) -> laravel::Result<()> {
    use app::models::OrganizationStatus;

    let user = User::factory().create().await?;
    let mut organization = Organization::factory().create().await?;
    OrganizationMembership::factory()
        .for_(OrganizationMembership::organization, &organization)
        .for_(OrganizationMembership::user, &user)
        .role(MembershipRole::Owner)
        .create()
        .await?;
    let selection = app
        .post("/active-organization")
        .acting_as(&user)
        .form([("slug", organization.slug.as_str())])
        .await;
    selection.assert_redirect_to("/dashboard");

    update!(organization {
        status: OrganizationStatus::Inactive
    })
    .await?;

    app.get(format!("/organizations/{}/members", organization.slug))
        .acting_as(&user)
        .with_cookies_from(&selection)
        .await
        .assert_not_found()
        .assert_session_missing("active_organization_id");
    app.post("/active-organization")
        .acting_as(&user)
        .form([("slug", organization.slug.as_str())])
        .await
        .assert_not_found();

    Ok(())
}
