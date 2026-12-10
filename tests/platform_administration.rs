use app::models::{MembershipRole, MembershipStatus, Organization, OrganizationMembership, User};
use laravel::model::update;
use laravel::testing::prelude::*;

#[laravel::test]
async fn platform_privileges_are_independent_of_organization_ownership(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let admin = User::factory().superadmin().create().await?;
    let organization = Organization::factory().create().await?;
    OrganizationMembership::factory()
        .role(MembershipRole::Owner)
        .for_(OrganizationMembership::organization, &organization)
        .for_(OrganizationMembership::user, &owner)
        .create()
        .await?;

    app.get("/admin").await.assert_redirect_to("/login");
    for path in ["/admin", "/admin/users", "/admin/organizations", "/admin/invitations"] {
        app.get(path).acting_as(&owner).await.assert_forbidden();
    }
    app.patch(format!("/admin/users/{}/access", owner.id))
        .acting_as(&owner)
        .form([("active", "true"), ("superadmin", "true")])
        .await
        .assert_forbidden();
    app.get("/dashboard")
        .acting_as(&owner)
        .with_session(json!({ "active_organization_id": organization.id }))
        .await
        .assert_inertia()
        .equals("platformAdmin", ());
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Dashboard")
        .equals("superadmins", 1)
        .equals("organizations", 1)
        .equals("platformAdmin.email", &admin.email);
    app.get(format!("/organizations/{}/members", organization.slug))
        .acting_as(&admin)
        .with_session(json!({ "active_organization_id": organization.id }))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn administrators_can_create_edit_filter_and_disable_organizations(app: Application) -> laravel::Result<()> {
    let admin = User::factory().superadmin().create().await?;
    let first_owner = User::factory().create().await?;
    let second_owner = User::factory().create().await?;
    let fields = [
        ("name", "Gestoría Centro"),
        ("slug", "centro"),
        ("status", "active"),
        ("owner_email", first_owner.email.as_str()),
    ];
    app.post("/admin/organizations")
        .acting_as(&admin)
        .form(fields)
        .await
        .assert_redirect();
    let organization = Organization::query()
        .filter(Organization::slug.eq("centro"))
        .first()
        .await?
        .unwrap();
    let path = format!("/admin/organizations/{}", organization.id);

    app.post("/admin/organizations")
        .acting_as(&admin)
        .from("/admin/organizations/create")
        .form(fields)
        .await
        .assert_invalid(&["slug"]);
    app.get(&path)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Admin/Organization")
        .equals("members.data.0.email", &first_owner.email)
        .equals("members.data.0.role", "owner");
    app.patch(&path)
        .acting_as(&admin)
        .form([
            ("name", "Gestoría Parque"),
            ("slug", "parque"),
            ("status", "inactive"),
            ("owner_email", second_owner.email.as_str()),
        ])
        .await
        .assert_redirect_to(&path);
    app.get("/admin/organizations?q=parque&status=inactive&sort=newest")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("organizations.data", 1)
        .equals("organizations.data.0.slug", "parque");
    app.get(&path)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("members.data", 2)
        .equals("members.data.1.role", "owner");
    app.post("/active-organization")
        .acting_as(&first_owner)
        .form([("slug", "parque")])
        .await
        .assert_not_found();
    app.patch(&path)
        .acting_as(&admin)
        .form([("name", "Gestoría Parque"), ("slug", "parque"), ("status", "active")])
        .await
        .assert_redirect_to(&path);
    app.post("/active-organization")
        .acting_as(&first_owner)
        .form([("slug", "parque")])
        .await
        .assert_redirect_to("/dashboard");
    Ok(())
}

fn database_sessions() -> Application {
    app::testing::configure()
        .with_env("SESSION_DRIVER", "database")
        .create()
}

#[laravel::test(app = database_sessions)]
async fn disabling_a_user_revokes_sessions_and_remember_cookies_even_after_reactivation(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().superadmin().create().await?;
    let user = User::factory().create().await?;
    let login = app
        .post("/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "password"),
            ("remember", "true"),
        ])
        .await;
    let remember = login.cookie("remember_web").unwrap();
    let path = format!("/admin/users/{}", user.id);

    app.patch(&path)
        .acting_as(&admin)
        .form([("name", "Persona editada"), ("email", &user.email)])
        .await
        .assert_redirect_to(&path);
    app.get(&path)
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("account.name", "Persona editada")
        .missing("account.password")
        .missing("account.remember_token");
    app.patch(format!("{path}/access"))
        .acting_as(&admin)
        .form([("active", "false"), ("superadmin", "false")])
        .await
        .assert_redirect_to(&path);
    app.get("/admin/users?q=editada&active=false")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .has_count("users.data", 1)
        .equals("users.data.0.active", false);
    app.get("/dashboard")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/login");
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_invalid(&["email"]);

    app.patch(format!("{path}/access"))
        .acting_as(&admin)
        .form([("active", "true"), ("superadmin", "true")])
        .await
        .assert_redirect_to(&path);
    app.get("/dashboard")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/login");
    app.get("/dashboard")
        .cookie("remember_web", &remember)
        .await
        .assert_redirect_to("/login");
    let new_session = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    app.get("/admin").with_cookies_from(&new_session).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn platform_changes_preserve_the_last_admin_and_each_organizations_last_active_owner(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().superadmin().create().await?;
    let owner = User::factory().create().await?;
    let backup = User::factory().create().await?;
    let organization = Organization::factory().create().await?;
    let mut membership = OrganizationMembership::factory()
        .role(MembershipRole::Owner)
        .inactive()
        .for_(OrganizationMembership::organization, &organization)
        .for_(OrganizationMembership::user, &backup)
        .create()
        .await?;
    OrganizationMembership::factory()
        .role(MembershipRole::Owner)
        .for_(OrganizationMembership::organization, &organization)
        .for_(OrganizationMembership::user, &owner)
        .create()
        .await?;

    for form in [
        [("active", "true"), ("superadmin", "false")],
        [("active", "false"), ("superadmin", "true")],
    ] {
        app.patch(format!("/admin/users/{}/access", admin.id))
            .acting_as(&admin)
            .form(form)
            .await
            .assert_invalid(&["access"]);
    }
    let path = format!("/admin/users/{}/access", owner.id);
    app.patch(&path)
        .acting_as(&admin)
        .form([("active", "false"), ("superadmin", "false")])
        .await
        .assert_invalid(&["access"]);
    update!(membership {
        status: MembershipStatus::Active
    })
    .await?;
    app.patch(&path)
        .acting_as(&admin)
        .form([("active", "false"), ("superadmin", "false")])
        .await
        .assert_valid(&[]);
    assert!(!User::find(owner.id).await?.unwrap().is_active);
    Ok(())
}
