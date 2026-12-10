use app::models::{MembershipRole, MembershipStatus, Organization, OrganizationMembership, User};
use laravel::db::{self, col, values};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_console_creates_an_organization_with_an_existing_owner(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let email = user.email.to_uppercase();
    app.command("organization:create")
        .expects_question("Nombre de la organización", "Gestoría Centro")
        .expects_question("Identificador de la organización", "GESTORIA-CENTRO")
        .expects_question("Correo electrónico del titular", &email)
        .await
        .assert_successful();

    let organization = Organization::query()
        .filter(Organization::slug.eq("gestoria-centro"))
        .first()
        .await?
        .expect("organization created");
    let membership = user
        .organization_memberships()
        .with(OrganizationMembership::organization)
        .first()
        .await?
        .expect("owner membership created");

    assert_eq!(membership.organization.id, organization.id);
    assert_eq!(membership.role, MembershipRole::Owner);
    assert_eq!(membership.status, MembershipStatus::Active);
    assert_eq!(organization.memberships().count().await?, 1);
    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn the_console_cannot_create_an_organization_for_an_unknown_user(app: Application) {
    app.command("organization:create")
        .expects_question("Nombre de la organización", "Gestoría Centro")
        .expects_question("Identificador de la organización", "gestoria-centro")
        .expects_question("Correo electrónico del titular", "desconocido@example.test")
        .await
        .assert_failed();

    app.assert_database_empty("organizations").await;
    app.assert_database_empty("organization_memberships").await;
}

#[laravel::test]
async fn organization_creation_rolls_back_if_the_owner_cannot_be_assigned(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    User::query().filter(User::id.eq(user.id)).delete().await?;

    let error = app::actions::organizations::create_with_owner("Gestoría Centro", "gestoria-centro", &user)
        .await
        .unwrap_err();
    assert!(db::is_foreign_key_violation(&error));
    app.assert_database_empty("organizations").await;

    Ok(())
}

#[laravel::test]
async fn postgres_enforces_tenant_uniqueness_foreign_keys_and_enum_values(app: Application) -> laravel::Result<()> {
    let membership = OrganizationMembership::factory()
        .role(MembershipRole::Owner)
        .create()
        .await?;
    let organization = Organization::find(membership.organization_id).await?.unwrap();

    let error = create!(Organization::factory() { slug: &organization.slug })
        .await
        .unwrap_err();
    assert!(db::is_unique_violation(&error));
    let error = create!(Organization::factory() { slug: "Invalid slug" })
        .await
        .unwrap_err();
    assert!(db::is_check_violation(&error));
    let error = create!(OrganizationMembership::factory() {
        organization_id: membership.organization_id,
        user_id: membership.user_id,
    })
    .await
    .unwrap_err();
    assert!(db::is_unique_violation(&error));

    let error = db::transaction(async |_| {
        db::table("organization_memberships")
            .filter(col("id").eq(membership.id))
            .update(values! { role: "superadmin" })
            .await
    })
    .await
    .unwrap_err();
    assert!(db::is_check_violation(&error));

    let error = db::transaction(async |_| {
        db::table("organization_memberships")
            .filter(col("id").eq(membership.id))
            .update(values! { status: "unknown" })
            .await
    })
    .await
    .unwrap_err();
    assert!(db::is_check_violation(&error));

    let error = db::transaction(async |_| {
        db::table("organizations")
            .filter(col("id").eq(organization.id))
            .update(values! { status: "unknown" })
            .await
    })
    .await
    .unwrap_err();
    assert!(db::is_check_violation(&error));

    let error = db::transaction(async |_| User::query().filter(User::id.eq(membership.user_id)).delete().await)
        .await
        .unwrap_err();
    // PostgreSQL reports RESTRICT separately from the usual foreign-key violation.
    assert!(
        error.to_string().contains("organization_memberships_user_id_foreign"),
        "{error:?}"
    );
    app.assert_model_exists(&membership).await;

    Ok(())
}
