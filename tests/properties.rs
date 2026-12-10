use app::models::{Community, MembershipRole, Organization, OrganizationMembership, Property, PropertyStatus, User};
use laravel::testing::prelude::*;

async fn owner_context(
    app: &Application,
) -> laravel::Result<(User, Organization, Community, laravel::testing::TestResponse)> {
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
    Ok((user, organization, community, session))
}

fn form(community: &Community, reference: &str) -> [(&'static str, String); 5] {
    [
        ("community_id", community.id.to_string()),
        ("reference", reference.into()),
        ("property_type", "residential".into()),
        ("built_area", "85.25".into()),
        ("participation_coefficient", "3.12500".into()),
    ]
}

#[laravel::test]
async fn properties_can_be_created_edited_filtered_and_counted(app: Application) -> laravel::Result<()> {
    let (owner, _, community, session) = owner_context(&app).await?;
    app.post("/properties")
        .acting_as(&owner)
        .with_cookies_from(&session)
        .form(form(&community, "A-1"))
        .await
        .assert_redirect();
    let property = Property::query().first().await?.unwrap();
    assert_eq!(property.built_area.unwrap().to_string(), "85.25");
    app.patch(format!("/properties/{}", property.id))
        .acting_as(&owner)
        .with_cookies_from(&session)
        .form(form(&community, "A-2"))
        .await
        .assert_redirect();
    app.get("/properties?q=A-2&status=active")
        .acting_as(&owner)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("counts.total", 1)
        .has_count("properties.data", 1);
    app.get(format!("/communities/{}", community.id))
        .acting_as(&owner)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("propertyCounts.total", 1)
        .has_count("properties.data", 1);
    app.get("/dashboard")
        .acting_as(&owner)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("propertyCount", 1);
    Ok(())
}

#[laravel::test]
async fn property_validation_status_pagination_and_duplicate_reference(app: Application) -> laravel::Result<()> {
    let (owner, _, community, session) = owner_context(&app).await?;
    app.post("/properties")
        .acting_as(&owner)
        .with_cookies_from(&session)
        .form([
            ("community_id", community.id.to_string()),
            ("reference", "".into()),
            ("property_type", "residential".into()),
            ("built_area", "-1".into()),
        ])
        .await
        .assert_invalid(&["reference", "built_area"]);
    for i in 0..27 {
        app.post("/properties")
            .acting_as(&owner)
            .with_cookies_from(&session)
            .form(form(&community, &format!("P-{i:02}")))
            .await
            .assert_redirect();
    }
    app.post("/properties")
        .acting_as(&owner)
        .with_cookies_from(&session)
        .form(form(&community, "P-00"))
        .await
        .assert_invalid(&["reference"]);
    app.get("/properties?page=2")
        .acting_as(&owner)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .has_count("properties.data", 2);
    let p = Property::query().first().await?.unwrap();
    app.patch(format!("/properties/{}/status", p.id))
        .acting_as(&owner)
        .with_cookies_from(&session)
        .form([("status", "archived")])
        .await
        .assert_redirect();
    assert_eq!(Property::find(p.id).await?.unwrap().status, PropertyStatus::Archived);
    Ok(())
}

#[laravel::test]
async fn assigned_roles_and_foreign_tenants_are_scoped(app: Application) -> laravel::Result<()> {
    let (owner, org, community, owner_session) = owner_context(&app).await?;
    let manager = User::factory().create().await?;
    let membership = OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &manager)
        .for_(OrganizationMembership::organization, &org)
        .role(MembershipRole::Manager)
        .create()
        .await?;
    let property = laravel::model::create!(Property {
        organization_id: org.id,
        community_id: community.id,
        reference: "A-1",
        property_type: app::models::PropertyType::Residential,
        status: PropertyStatus::Active
    })
    .await?;
    let foreign = Organization::factory().create().await?;
    let foreign_community = Community::factory()
        .for_(Community::organization, &foreign)
        .create()
        .await?;
    let foreign_property = laravel::model::create!(Property {
        organization_id: foreign.id,
        community_id: foreign_community.id,
        reference: "F-1",
        property_type: app::models::PropertyType::Residential,
        status: PropertyStatus::Active
    })
    .await?;
    let ms = app
        .post(format!("/communities/{}/members/{}", community.id, membership.id))
        .acting_as(&owner)
        .with_cookies_from(&owner_session)
        .await;
    ms.assert_redirect();
    let manager_session = app
        .post("/active-organization")
        .acting_as(&manager)
        .form([("slug", org.slug.as_str())])
        .await;
    app.get(format!("/properties/{}", property.id))
        .acting_as(&manager)
        .with_cookies_from(&manager_session)
        .await
        .assert_ok();
    app.get(format!("/properties/{}", foreign_property.id))
        .acting_as(&manager)
        .with_cookies_from(&manager_session)
        .await
        .assert_not_found();
    app.patch(format!("/properties/{}/status", property.id))
        .acting_as(&manager)
        .with_cookies_from(&manager_session)
        .form([("status", "archived")])
        .await
        .assert_forbidden();
    app.assert_database_count("properties", 2).await;
    Ok(())
}
