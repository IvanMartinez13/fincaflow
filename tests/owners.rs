use app::models::{MembershipRole, Organization, OrganizationMembership, Owner, OwnerStatus, User};
use laravel::testing::prelude::*;

async fn context(
    app: &Application,
    role: MembershipRole,
) -> laravel::Result<(User, Organization, laravel::testing::TestResponse)> {
    let user = User::factory().create().await?;
    let org = Organization::factory().create().await?;
    OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &user)
        .for_(OrganizationMembership::organization, &org)
        .role(role)
        .create()
        .await?;
    let session = app
        .post("/active-organization")
        .acting_as(&user)
        .form([("slug", org.slug.as_str())])
        .await;
    Ok((user, org, session))
}
fn individual(tax: &'static str) -> [(&'static str, &'static str); 6] {
    [
        ("owner_type", "individual"),
        ("first_name", "Elena"),
        ("last_name", "López"),
        ("tax_id", tax),
        ("preferred_language", "es"),
        ("email", "elena@example.test"),
    ]
}
#[laravel::test]
async fn owners_crud_normalizes_tax_id_and_updates_dashboard(app: Application) -> laravel::Result<()> {
    let (user, org, session) = context(&app, MembershipRole::Owner).await?;
    app.post("/owners")
        .acting_as(&user)
        .with_cookies_from(&session)
        .form(individual(" xz-123. ab "))
        .await
        .assert_redirect();
    let owner = Owner::query().first().await?.unwrap();
    assert_eq!(owner.tax_id.as_deref(), Some("XZ123AB"));
    app.patch(format!("/owners/{}", owner.id))
        .acting_as(&user)
        .with_cookies_from(&session)
        .form([
            ("owner_type", "company"),
            ("company_name", "Acme SL"),
            ("tax_id", "XZ123AB"),
            ("preferred_language", "es"),
        ])
        .await
        .assert_redirect();
    app.get("/owners?q=acme&status=active")
        .acting_as(&user)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("counts.total", 1)
        .has_count("owners.data", 1);
    app.get("/dashboard")
        .acting_as(&user)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("ownerCount", 1);
    assert_eq!(org.id, owner.organization_id);
    Ok(())
}
#[laravel::test]
async fn owner_forms_validate_identity_and_tax_id_uniqueness(app: Application) -> laravel::Result<()> {
    let (user, _, session) = context(&app, MembershipRole::Admin).await?;
    app.post("/owners")
        .acting_as(&user)
        .with_cookies_from(&session)
        .form([
            ("owner_type", "company"),
            ("first_name", "Eva"),
            ("preferred_language", "es"),
        ])
        .await
        .assert_invalid(&["company_name"]);
    app.post("/owners")
        .acting_as(&user)
        .with_cookies_from(&session)
        .form([
            ("owner_type", "individual"),
            ("first_name", "Eva"),
            ("last_name", "Pérez"),
            ("preferred_language", "es"),
            ("tax_id", "AA-10"),
        ])
        .await
        .assert_redirect();
    app.post("/owners")
        .acting_as(&user)
        .with_cookies_from(&session)
        .form([
            ("owner_type", "company"),
            ("company_name", "Otra SL"),
            ("preferred_language", "es"),
            ("tax_id", "aa10"),
        ])
        .await
        .assert_invalid(&["tax_id"]);
    Ok(())
}

#[laravel::test]
async fn owners_search_filters_sort_paginate_and_restore_without_physical_deletion(
    app: Application,
) -> laravel::Result<()> {
    use laravel::model::create;

    let (user, org, session) = context(&app, MembershipRole::Owner).await?;
    for i in 0..27 {
        create!(Owner::factory() {
            organization_id: org.id,
            owner_type: app::models::OwnerType::Individual,
            first_name: format!("Persona {i:02}"),
            last_name: "Prueba",
            tax_id: format!("ID{i:02}"),
            preferred_language: "es",
            status: OwnerStatus::Active
        })
        .await?;
    }
    let company = create!(Owner::factory() {
        organization_id: org.id,
        owner_type: app::models::OwnerType::Company,
        company_name: "Comercial Zaragoza",
        tax_id: "ES-Z-22",
        city: "Zaragoza",
        preferred_language: "es",
        status: OwnerStatus::Archived
    })
    .await?;
    let foreign = Organization::factory().create().await?;
    create!(Owner::factory() {
        organization_id: foreign.id,
        owner_type: app::models::OwnerType::Company,
        company_name: "Sociedad ajena",
        preferred_language: "es"
    })
    .await?;

    app.get("/owners?sort=name_desc")
        .acting_as(&user)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("counts.total", 28)
        .has_count("owners.data", 25);
    app.get("/owners?sort=name_desc&page=2")
        .acting_as(&user)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .has_count("owners.data", 3);
    app.get("/owners?q=Zaragoza&owner_type=company&status=archived")
        .acting_as(&user)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .has_count("owners.data", 1)
        .equals("owners.data.0.company_name", "Comercial Zaragoza");

    app.patch(format!("/owners/{}/status", company.id))
        .acting_as(&user)
        .with_cookies_from(&session)
        .form([("status", "active")])
        .await
        .assert_redirect();
    assert_eq!(Owner::find(company.id).await?.unwrap().status, OwnerStatus::Active);
    assert_eq!(
        Owner::query().filter(Owner::organization_id.eq(org.id)).count().await?,
        28
    );
    Ok(())
}
#[laravel::test]
async fn managers_and_employees_only_see_related_owners_and_cannot_manage_owners(
    app: Application,
) -> laravel::Result<()> {
    let (owner, org, owner_session) = context(&app, MembershipRole::Owner).await?;
    app.post("/owners")
        .acting_as(&owner)
        .with_cookies_from(&owner_session)
        .form(individual(""))
        .await
        .assert_redirect();
    let record = Owner::query().first().await?.unwrap();
    let foreign = Organization::factory().create().await?;
    let foreign_owner = Owner::factory().for_(Owner::organization, &foreign).create().await?;
    for role in [MembershipRole::Manager, MembershipRole::Employee] {
        let user = User::factory().create().await?;
        OrganizationMembership::factory()
            .for_(OrganizationMembership::user, &user)
            .for_(OrganizationMembership::organization, &org)
            .role(role)
            .create()
            .await?;
        let session = app
            .post("/active-organization")
            .acting_as(&user)
            .form([("slug", org.slug.as_str())])
            .await;
        app.get("/owners")
            .acting_as(&user)
            .with_cookies_from(&session)
            .await
            .assert_inertia()
            .has_count("owners.data", 0);
        app.get(format!("/owners/{}", record.id))
            .acting_as(&user)
            .with_cookies_from(&session)
            .await
            .assert_not_found();
        app.get("/owners/create")
            .acting_as(&user)
            .with_cookies_from(&session)
            .await
            .assert_forbidden();
        app.post("/owners")
            .acting_as(&user)
            .with_cookies_from(&session)
            .form(individual(""))
            .await
            .assert_forbidden();
        app.patch(format!("/owners/{}/status", record.id))
            .acting_as(&user)
            .with_cookies_from(&session)
            .form([("status", "archived")])
            .await
            .assert_forbidden();
    }
    app.get(format!("/owners/{}", foreign_owner.id))
        .acting_as(&owner)
        .with_cookies_from(&owner_session)
        .await
        .assert_not_found();
    app.patch(format!("/owners/{}/status", record.id))
        .acting_as(&owner)
        .with_cookies_from(&owner_session)
        .form([("status", "archived")])
        .await
        .assert_redirect();
    assert_eq!(Owner::find(record.id).await?.unwrap().status, OwnerStatus::Archived);
    app.assert_database_count("owners", 2).await;
    assert_ne!(org.id, foreign.id);
    Ok(())
}
