use app::models::{
    Community, CommunityAssignment, MembershipRole, Organization, OrganizationMembership, Owner, OwnerStatus,
    OwnerType, Property, PropertyOwnership, PropertyStatus, PropertyType, User,
};
use laravel::testing::prelude::*;
use laravel::{db, model::create, numeric::Decimal, time::civil::Date};

struct Setup {
    user: User,
    organization: Organization,
    community: Community,
    property: Property,
    first_owner: Owner,
    second_owner: Owner,
    session: laravel::testing::TestResponse,
}

async fn setup(app: &Application) -> laravel::Result<Setup> {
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
    let property = create!(Property::factory() {
        organization_id: organization.id,
        community_id: community.id,
        reference: "V-1",
        property_type: PropertyType::Residential,
        status: PropertyStatus::Active
    })
    .await?;
    let first_owner = create!(Owner::factory() {
        organization_id: organization.id,
        owner_type: OwnerType::Individual,
        first_name: "Lucía",
        last_name: "Vega",
        preferred_language: "es",
        status: OwnerStatus::Active
    })
    .await?;
    let second_owner = create!(Owner::factory() {
        organization_id: organization.id,
        owner_type: OwnerType::Company,
        company_name: "Inversiones Costa SL",
        preferred_language: "es",
        status: OwnerStatus::Active
    })
    .await?;
    let session = app
        .post("/active-organization")
        .acting_as(&user)
        .form([("slug", organization.slug.as_str())])
        .await;
    Ok(Setup {
        user,
        organization,
        community,
        property,
        first_owner,
        second_owner,
        session,
    })
}

fn relation_form(owner: &Owner, percentage: &str, start: &str) -> [(String, String); 4] {
    [
        ("owner_id".into(), owner.id.to_string()),
        ("ownership_percentage".into(), percentage.into()),
        ("start_date".into(), start.into()),
        ("is_primary_contact".into(), "true".into()),
    ]
}

async fn add(app: &Application, setup: &Setup, owner: &Owner, percentage: &str, start: &str) -> PropertyOwnership {
    app.post(format!("/properties/{}/ownerships", setup.property.id))
        .acting_as(&setup.user)
        .with_cookies_from(&setup.session)
        .form(relation_form(owner, percentage, start))
        .await
        .assert_redirect();
    PropertyOwnership::query()
        .filter(PropertyOwnership::property_id.eq(setup.property.id))
        .filter(PropertyOwnership::owner_id.eq(owner.id))
        .first()
        .await
        .unwrap()
        .unwrap()
}

#[laravel::test]
async fn one_owner_can_have_multiple_properties_and_one_property_multiple_owners(
    app: Application,
) -> laravel::Result<()> {
    let setup = setup(&app).await?;
    let first = add(&app, &setup, &setup.first_owner, "60.25", "2026-01-01").await;
    add(&app, &setup, &setup.second_owner, "39.75", "2026-01-01").await;

    let second_property = create!(Property::factory() {
        organization_id: setup.organization.id,
        community_id: setup.community.id,
        reference: "V-2",
        property_type: PropertyType::Residential,
        status: PropertyStatus::Active
    })
    .await?;
    app.post(format!("/properties/{}/ownerships", second_property.id))
        .acting_as(&setup.user)
        .with_cookies_from(&setup.session)
        .form(relation_form(&setup.first_owner, "100", "2026-01-01"))
        .await
        .assert_redirect();

    app.get(format!("/properties/{}", setup.property.id))
        .acting_as(&setup.user)
        .with_cookies_from(&setup.session)
        .await
        .assert_inertia()
        .equals("ownershipTotal", "100.00000")
        .equals("outstanding", "0.00000")
        .has_count("ownerships", 2);
    app.get(format!("/owners/{}", setup.first_owner.id))
        .acting_as(&setup.user)
        .with_cookies_from(&setup.session)
        .await
        .assert_inertia()
        .has_count("ownerships", 2);
    assert_eq!(first.ownership_percentage.to_string(), "60.25000");
    Ok(())
}

#[laravel::test]
async fn percentages_overlaps_and_dates_are_validated_with_half_open_intervals(
    app: Application,
) -> laravel::Result<()> {
    let setup = setup(&app).await?;
    add(&app, &setup, &setup.first_owner, "70", "2026-01-01").await;
    app.post(format!("/properties/{}/ownerships", setup.property.id))
        .acting_as(&setup.user)
        .with_cookies_from(&setup.session)
        .form(relation_form(&setup.second_owner, "30", "2026-01-01"))
        .await
        .assert_redirect();
    let third_owner = Owner::factory()
        .for_(Owner::organization, &setup.organization)
        .create()
        .await?;
    app.post(format!("/properties/{}/ownerships", setup.property.id))
        .acting_as(&setup.user)
        .with_cookies_from(&setup.session)
        .form(relation_form(&third_owner, "0.00001", "2026-01-01"))
        .await
        .assert_invalid(&["ownership_percentage"]);
    app.post(format!("/properties/{}/ownerships", setup.property.id))
        .acting_as(&setup.user)
        .with_cookies_from(&setup.session)
        .form(relation_form(&third_owner, "0", "2026-01-01"))
        .await
        .assert_invalid(&["ownership_percentage"]);
    app.post(format!("/properties/{}/ownerships", setup.property.id))
        .acting_as(&setup.user)
        .with_cookies_from(&setup.session)
        .form(relation_form(&third_owner, "101", "2026-01-01"))
        .await
        .assert_invalid(&["ownership_percentage"]);
    app.post(format!("/properties/{}/ownerships", setup.property.id))
        .acting_as(&setup.user)
        .with_cookies_from(&setup.session)
        .form(relation_form(&setup.first_owner, "1", "2026-06-01"))
        .await
        .assert_invalid(&["owner_id"]);
    app.post(format!("/properties/{}/ownerships", setup.property.id))
        .acting_as(&setup.user)
        .with_cookies_from(&setup.session)
        .form([
            ("owner_id", setup.second_owner.id.to_string()),
            ("ownership_percentage", "1".into()),
            ("start_date", "2026-01-01".into()),
            ("end_date", "2025-12-31".into()),
        ])
        .await
        .assert_invalid(&["end_date"]);
    let first = PropertyOwnership::query()
        .filter(PropertyOwnership::property_id.eq(setup.property.id))
        .filter(PropertyOwnership::owner_id.eq(setup.first_owner.id))
        .first()
        .await?
        .unwrap();
    app.patch(format!("/properties/{}/ownerships/{}/end", setup.property.id, first.id))
        .acting_as(&setup.user)
        .with_cookies_from(&setup.session)
        .form([("end_date", "2027-01-01")])
        .await
        .assert_redirect();
    app.post(format!("/properties/{}/ownerships", setup.property.id))
        .acting_as(&setup.user)
        .with_cookies_from(&setup.session)
        .form(relation_form(&setup.first_owner, "70", "2027-01-01"))
        .await
        .assert_redirect();
    Ok(())
}

#[laravel::test]
async fn future_ownerships_cannot_push_a_later_total_over_one_hundred(app: Application) -> laravel::Result<()> {
    let setup = setup(&app).await?;
    add(&app, &setup, &setup.first_owner, "70", "2027-01-01").await;
    app.post(format!("/properties/{}/ownerships", setup.property.id))
        .acting_as(&setup.user)
        .with_cookies_from(&setup.session)
        .form(relation_form(&setup.second_owner, "40", "2026-01-01"))
        .await
        .assert_invalid(&["ownership_percentage"]);
    Ok(())
}

#[laravel::test]
async fn transfer_keeps_history_and_primary_contact_is_unique(app: Application) -> laravel::Result<()> {
    let setup = setup(&app).await?;
    let previous_first = add(&app, &setup, &setup.first_owner, "60", "2026-01-01").await;
    let previous_second = add(&app, &setup, &setup.second_owner, "40", "2026-01-01").await;
    assert!(
        !PropertyOwnership::find(previous_first.id)
            .await?
            .unwrap()
            .is_primary_contact
    );
    assert!(
        PropertyOwnership::find(previous_second.id)
            .await?
            .unwrap()
            .is_primary_contact
    );
    let replacement_owner = Owner::factory()
        .for_(Owner::organization, &setup.organization)
        .create()
        .await?;
    let transfer_date = (laravel::time::today().plus(1.day())).to_string();
    app.post(format!("/properties/{}/ownerships/replace", setup.property.id))
        .acting_as(&setup.user)
        .with_cookies_from(&setup.session)
        .form(relation_form(&replacement_owner, "100", &transfer_date))
        .await
        .assert_redirect();
    let previous = PropertyOwnership::find(previous_second.id).await?.unwrap();
    assert_eq!(previous.end_date.unwrap().to_string(), transfer_date);
    assert!(previous.is_primary_contact);
    let current = PropertyOwnership::query()
        .filter(PropertyOwnership::property_id.eq(setup.property.id))
        .filter(PropertyOwnership::owner_id.eq(replacement_owner.id))
        .first()
        .await?
        .unwrap();
    assert!(current.is_primary_contact);
    app.patch(format!(
        "/properties/{}/ownerships/{}/primary",
        setup.property.id, previous.id
    ))
    .acting_as(&setup.user)
    .with_cookies_from(&setup.session)
    .form([("is_primary_contact", "true")])
    .await
    .assert_redirect();
    let current = PropertyOwnership::find(current.id).await?.unwrap();
    assert!(current.is_primary_contact);
    app.get(format!("/communities/{}", setup.community.id))
        .acting_as(&setup.user)
        .with_cookies_from(&setup.session)
        .await
        .assert_inertia()
        .has_count("communityOwners", 3);
    Ok(())
}

#[laravel::test]
async fn managers_and_employees_are_scoped_to_assigned_communities(app: Application) -> laravel::Result<()> {
    let setup = setup(&app).await?;
    add(&app, &setup, &setup.first_owner, "60", "2026-01-01").await;
    let manager = User::factory().create().await?;
    let manager_membership = OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &manager)
        .for_(OrganizationMembership::organization, &setup.organization)
        .role(MembershipRole::Manager)
        .create()
        .await?;
    create!(CommunityAssignment {
        organization_id: setup.organization.id,
        community_id: setup.community.id,
        organization_membership_id: manager_membership.id
    })
    .await?;
    let manager_session = app
        .post("/active-organization")
        .acting_as(&manager)
        .form([("slug", setup.organization.slug.as_str())])
        .await;
    app.get("/owners")
        .acting_as(&manager)
        .with_cookies_from(&manager_session)
        .await
        .assert_inertia()
        .has_count("owners.data", 1);
    app.get(format!("/owners/{}/edit", setup.first_owner.id))
        .acting_as(&manager)
        .with_cookies_from(&manager_session)
        .await
        .assert_forbidden();
    app.post("/owners")
        .acting_as(&manager)
        .with_cookies_from(&manager_session)
        .form([
            ("owner_type", "individual"),
            ("first_name", "No"),
            ("last_name", "Permitido"),
            ("preferred_language", "es"),
        ])
        .await
        .assert_forbidden();

    let unassigned_community = Community::factory()
        .for_(Community::organization, &setup.organization)
        .create()
        .await?;
    let unassigned_property = create!(Property::factory() {
        organization_id: setup.organization.id,
        community_id: unassigned_community.id,
        reference: "NO-ASIGNADA",
        property_type: PropertyType::Residential,
        status: PropertyStatus::Active
    })
    .await?;
    let unrelated_owner = Owner::factory()
        .for_(Owner::organization, &setup.organization)
        .create()
        .await?;
    create!(PropertyOwnership {
        organization_id: setup.organization.id,
        property_id: unassigned_property.id,
        owner_id: unrelated_owner.id,
        ownership_percentage: "100".parse::<Decimal>().unwrap(),
        start_date: "2026-01-01".parse::<Date>().unwrap(),
        is_primary_contact: false
    })
    .await?;
    app.get(format!("/properties/{}", unassigned_property.id))
        .acting_as(&manager)
        .with_cookies_from(&manager_session)
        .await
        .assert_not_found();
    app.get(format!("/owners/{}", unrelated_owner.id))
        .acting_as(&manager)
        .with_cookies_from(&manager_session)
        .await
        .assert_not_found();

    app.get(format!("/owners/{}", setup.first_owner.id))
        .acting_as(&manager)
        .with_cookies_from(&manager_session)
        .await
        .assert_inertia()
        .has_count("ownerships", 1);
    app.post(format!("/properties/{}/ownerships", setup.property.id))
        .acting_as(&manager)
        .with_cookies_from(&manager_session)
        .form(relation_form(&setup.second_owner, "40", "2027-01-01"))
        .await
        .assert_redirect();

    let employee = User::factory().create().await?;
    let employee_membership = OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &employee)
        .for_(OrganizationMembership::organization, &setup.organization)
        .role(MembershipRole::Employee)
        .create()
        .await?;
    create!(CommunityAssignment {
        organization_id: setup.organization.id,
        community_id: setup.community.id,
        organization_membership_id: employee_membership.id
    })
    .await?;
    let employee_session = app
        .post("/active-organization")
        .acting_as(&employee)
        .form([("slug", setup.organization.slug.as_str())])
        .await;
    app.get(format!("/properties/{}", setup.property.id))
        .acting_as(&employee)
        .with_cookies_from(&employee_session)
        .await
        .assert_inertia()
        .equals("canManageOwnerships", false);
    app.get("/owners")
        .acting_as(&employee)
        .with_cookies_from(&employee_session)
        .await
        .assert_inertia()
        .equals("canManage", false)
        .has_count("owners.data", 2);
    app.get(format!("/owners/{}", unrelated_owner.id))
        .acting_as(&employee)
        .with_cookies_from(&employee_session)
        .await
        .assert_not_found();
    app.post(format!("/properties/{}/ownerships", setup.property.id))
        .acting_as(&employee)
        .with_cookies_from(&employee_session)
        .form(relation_form(&setup.second_owner, "0.5", "2028-01-01"))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn organization_foreign_keys_reject_cross_tenant_links(app: Application) -> laravel::Result<()> {
    let setup = setup(&app).await?;
    let other_organization = Organization::factory().create().await?;
    let foreign_community = Community::factory()
        .for_(Community::organization, &other_organization)
        .create()
        .await?;
    let foreign_property = create!(Property::factory() {
        organization_id: other_organization.id,
        community_id: foreign_community.id,
        reference: "FOREIGN",
        property_type: PropertyType::Residential,
        status: PropertyStatus::Active
    })
    .await?;
    let foreign_owner = Owner::factory()
        .for_(Owner::organization, &other_organization)
        .create()
        .await?;
    app.get(format!("/properties/{}", foreign_property.id))
        .acting_as(&setup.user)
        .with_cookies_from(&setup.session)
        .await
        .assert_not_found();
    app.get(format!("/owners/{}", foreign_owner.id))
        .acting_as(&setup.user)
        .with_cookies_from(&setup.session)
        .await
        .assert_not_found();
    let result = create!(PropertyOwnership {
        organization_id: setup.organization.id,
        property_id: foreign_property.id,
        owner_id: setup.first_owner.id,
        ownership_percentage: "50".parse::<Decimal>().unwrap(),
        start_date: "2026-01-01".parse::<Date>().unwrap(),
        is_primary_contact: false
    })
    .await;
    assert!(result.as_ref().is_err_and(db::is_foreign_key_violation));
    Ok(())
}

#[laravel::test]
async fn concurrent_writes_serialize_percentage_validation_on_the_property(app: Application) -> laravel::Result<()> {
    let setup = setup(&app).await?;
    let third_owner = Owner::factory()
        .for_(Owner::organization, &setup.organization)
        .create()
        .await?;
    let path = format!("/properties/{}/ownerships", setup.property.id);
    let (left, right) = tokio::join!(
        app.post(&path)
            .acting_as(&setup.user)
            .with_cookies_from(&setup.session)
            .form(relation_form(&setup.first_owner, "60", "2026-01-01")),
        app.post(&path)
            .acting_as(&setup.user)
            .with_cookies_from(&setup.session)
            .form(relation_form(&third_owner, "60", "2026-01-01")),
    );
    left.assert_redirect();
    right.assert_redirect();
    assert_eq!(
        PropertyOwnership::query()
            .filter(PropertyOwnership::property_id.eq(setup.property.id))
            .count()
            .await?,
        1
    );
    Ok(())
}
