use app::models::{
    Community, CommunityAssignment, Document, DocumentCategory, DocumentStatus, Incident, MembershipRole, Organization,
    OrganizationMembership, User,
};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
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

fn pdf() -> Attachment {
    Attachment::from_data(b"%PDF-1.7\nminimal test pdf\n%%EOF".to_vec(), "acta.pdf")
}

async fn upload_pdf(
    app: &Application,
    user: &User,
    session: &laravel::testing::TestResponse,
    community: &Community,
    title: &str,
) {
    app.post("/documents")
        .acting_as(user)
        .with_cookies_from(session)
        .attach("file", pdf())
        .form([
            ("community_id", community.id.to_string()),
            ("title", title.into()),
            ("category", "minutes".into()),
            ("document_date", "2026-12-10".into()),
        ])
        .await
        .assert_redirect();
}

#[laravel::test]
async fn documents_upload_preview_download_metadata_archive_and_restore(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let (owner, _, community, session) = owner_context(&app).await?;
    upload_pdf(&app, &owner, &session, &community, "Acta de diciembre").await;
    let document = Document::query().first().await?.unwrap();
    assert_eq!(document.original_filename, "acta.pdf");
    assert_eq!(document.status, DocumentStatus::Active);
    assert!(document.storage_path.starts_with("documents/"));
    assert!(!document.storage_path.contains(".."));
    disk.assert_exists(&document.storage_path).await;

    let download = app
        .get(format!("/documents/{}/download", document.id))
        .acting_as(&owner)
        .with_cookies_from(&session)
        .await;
    download.assert_ok();
    download.assert_header_contains("content-disposition", "attachment");
    download.assert_header("x-content-type-options", "nosniff");
    let preview = app
        .get(format!("/documents/{}/preview", document.id))
        .acting_as(&owner)
        .with_cookies_from(&session)
        .await;
    preview.assert_ok();
    preview.assert_header_contains("content-security-policy", "sandbox");

    app.patch(format!("/documents/{}", document.id))
        .acting_as(&owner)
        .with_cookies_from(&session)
        .form([
            ("title", "Acta revisada"),
            ("description", "Descripción nueva"),
            ("category", "contract"),
            ("document_date", "2026-12-11"),
        ])
        .await
        .assert_redirect();
    assert_eq!(Document::find(document.id).await?.unwrap().title, "Acta revisada");
    app.patch(format!("/documents/{}/archive", document.id))
        .acting_as(&owner)
        .with_cookies_from(&session)
        .await
        .assert_redirect();
    assert_eq!(
        Document::find(document.id).await?.unwrap().status,
        DocumentStatus::Archived
    );
    app.get("/documents?status=archived&q=revisada")
        .acting_as(&owner)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Documents/Index")
        .has_count("documents.data", 1);
    app.patch(format!("/documents/{}/restore", document.id))
        .acting_as(&owner)
        .with_cookies_from(&session)
        .await
        .assert_redirect();
    assert_eq!(
        Document::find(document.id).await?.unwrap().status,
        DocumentStatus::Active
    );
    Ok(())
}

#[laravel::test]
async fn document_upload_rejects_mime_size_and_inconsistent_relations(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let (owner, organization, community, session) = owner_context(&app).await?;
    app.post("/documents")
        .acting_as(&owner)
        .with_cookies_from(&session)
        .attach(
            "file",
            Attachment::from_data(b"<html>no</html>".to_vec(), "attack.html"),
        )
        .form([
            ("community_id", community.id.to_string()),
            ("title", "No permitido".into()),
            ("category", "other".into()),
        ])
        .await
        .assert_invalid(&["file"]);

    app.post("/documents")
        .acting_as(&owner)
        .with_cookies_from(&session)
        .attach("file", Attachment::from_data(b"<svg></svg>".to_vec(), "imagen.jpg"))
        .form([
            ("community_id", community.id.to_string()),
            ("title", "Imagen falsa".into()),
            ("category", "photograph".into()),
        ])
        .await
        .assert_invalid(&["file"]);

    app.post("/documents")
        .acting_as(&owner)
        .with_cookies_from(&session)
        .attach("file", Attachment::fake("large.pdf", 20 * 1024 + 1))
        .form([
            ("community_id", community.id.to_string()),
            ("title", "Demasiado grande".into()),
            ("category", "other".into()),
        ])
        .await
        .assert_invalid(&["file"]);

    let foreign_organization = Organization::factory().create().await?;
    let foreign_community = Community::factory()
        .for_(Community::organization, &foreign_organization)
        .create()
        .await?;
    app.post("/documents")
        .acting_as(&owner)
        .with_cookies_from(&session)
        .attach("file", pdf())
        .form([
            ("community_id", foreign_community.id.to_string()),
            ("title", "Vínculo manipulado".into()),
            ("category", "other".into()),
        ])
        .await
        .assert_not_found();
    assert_eq!(
        Document::query()
            .filter(Document::organization_id.eq(organization.id))
            .count()
            .await?,
        0
    );
    Ok(())
}

#[laravel::test]
async fn documents_filters_and_pages_results_and_dashboard_counts_visible_rows(
    app: Application,
) -> laravel::Result<()> {
    let (owner, organization, community, session) = owner_context(&app).await?;
    for index in 0..26 {
        create!(Document {
            organization_id: organization.id,
            community_id: community.id,
            uploaded_by_user_id: owner.id,
            title: format!("Acta {index:02}"),
            category: DocumentCategory::Minutes,
            original_filename: format!("acta-{index:02}.pdf"),
            storage_path: format!("documents/fixture-{index:02}.pdf"),
            disk: "local",
            mime_type: "application/pdf",
            size_bytes: 32,
            status: DocumentStatus::Active,
        })
        .await?;
    }
    app.get("/documents?q=Acta&category=minutes&sort=title&page=2")
        .acting_as(&owner)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .component("Documents/Index")
        .equals("counts.total", 26)
        .has_count("documents.data", 1);
    app.get("/dashboard")
        .acting_as(&owner)
        .with_cookies_from(&session)
        .await
        .assert_inertia()
        .equals("documentCount", 26);
    Ok(())
}

#[laravel::test]
async fn document_visibility_is_limited_by_membership_and_community_assignment(
    app: Application,
) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let (owner, organization, community, owner_session) = owner_context(&app).await?;
    upload_pdf(&app, &owner, &owner_session, &community, "Documento del portal").await;
    let document = Document::query().first().await?.unwrap();

    let employee = User::factory().create().await?;
    let employee_membership = OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &employee)
        .for_(OrganizationMembership::organization, &organization)
        .role(MembershipRole::Employee)
        .create()
        .await?;
    create!(CommunityAssignment {
        organization_id: organization.id,
        community_id: community.id,
        organization_membership_id: employee_membership.id,
    })
    .await?;
    let employee_session = app
        .post("/active-organization")
        .acting_as(&employee)
        .form([("slug", organization.slug.as_str())])
        .await;
    app.get(format!("/documents/{}", document.id))
        .acting_as(&employee)
        .with_cookies_from(&employee_session)
        .await
        .assert_inertia()
        .component("Documents/Show");
    app.get(format!("/documents/{}/download", document.id))
        .acting_as(&employee)
        .with_cookies_from(&employee_session)
        .await
        .assert_ok();
    app.patch(format!("/documents/{}/archive", document.id))
        .acting_as(&employee)
        .with_cookies_from(&employee_session)
        .await
        .assert_forbidden();

    let outsider = User::factory().create().await?;
    let other_organization = Organization::factory().create().await?;
    OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &outsider)
        .for_(OrganizationMembership::organization, &other_organization)
        .role(MembershipRole::Owner)
        .create()
        .await?;
    let outsider_session = app
        .post("/active-organization")
        .acting_as(&outsider)
        .form([("slug", other_organization.slug.as_str())])
        .await;
    app.get(format!("/documents/{}/download", document.id))
        .acting_as(&outsider)
        .with_cookies_from(&outsider_session)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn employees_can_add_attachments_to_incidents_in_assigned_communities(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let (owner, organization, community, owner_session) = owner_context(&app).await?;
    app.post("/incidents")
        .acting_as(&owner)
        .with_cookies_from(&owner_session)
        .form([
            ("community_id", community.id.to_string()),
            ("title", "Puerta del portal".into()),
            ("description", "No cierra bien".into()),
            ("category", "maintenance".into()),
            ("priority", "medium".into()),
            ("due_date", "".into()),
        ])
        .await
        .assert_redirect();
    let incident = Incident::query().first().await?.unwrap();
    let employee = User::factory().create().await?;
    let membership = OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &employee)
        .for_(OrganizationMembership::organization, &organization)
        .role(MembershipRole::Employee)
        .create()
        .await?;
    create!(CommunityAssignment {
        organization_id: organization.id,
        community_id: community.id,
        organization_membership_id: membership.id,
    })
    .await?;
    let session = app
        .post("/active-organization")
        .acting_as(&employee)
        .form([("slug", organization.slug.as_str())])
        .await;
    app.post("/documents")
        .acting_as(&employee)
        .with_cookies_from(&session)
        .attach("file", pdf())
        .form([
            ("incident_id", incident.id.to_string()),
            ("title", "Foto de reparación".into()),
            ("category", "photograph".into()),
        ])
        .await
        .assert_redirect();
    let document = Document::query().first().await?.unwrap();
    assert_eq!(document.incident_id, Some(incident.id));
    assert_eq!(document.community_id, Some(community.id));
    Ok(())
}

#[laravel::test]
async fn managers_can_manage_assigned_community_documents_but_not_general_or_unassigned_files(
    app: Application,
) -> laravel::Result<()> {
    let _disk = storage::fake("local")?;
    let (owner, organization, community, owner_session) = owner_context(&app).await?;
    let manager = User::factory().create().await?;
    let membership = OrganizationMembership::factory()
        .for_(OrganizationMembership::user, &manager)
        .for_(OrganizationMembership::organization, &organization)
        .role(MembershipRole::Manager)
        .create()
        .await?;
    create!(CommunityAssignment {
        organization_id: organization.id,
        community_id: community.id,
        organization_membership_id: membership.id,
    })
    .await?;
    let session = app
        .post("/active-organization")
        .acting_as(&manager)
        .form([("slug", organization.slug.as_str())])
        .await;
    upload_pdf(&app, &manager, &session, &community, "Archivo asignado").await;
    let document = Document::query().first().await?.unwrap();
    app.patch(format!("/documents/{}/archive", document.id))
        .acting_as(&manager)
        .with_cookies_from(&session)
        .await
        .assert_redirect();

    app.post("/documents")
        .acting_as(&manager)
        .with_cookies_from(&session)
        .attach("file", pdf())
        .form([("title", "General".to_owned()), ("category", "other".to_owned())])
        .await
        .assert_forbidden();

    let unassigned = Community::factory()
        .for_(Community::organization, &organization)
        .create()
        .await?;
    app.post("/documents")
        .acting_as(&manager)
        .with_cookies_from(&session)
        .attach("file", pdf())
        .form([
            ("community_id", unassigned.id.to_string()),
            ("title", "Fuera de ámbito".into()),
            ("category", "other".into()),
        ])
        .await
        .assert_not_found();
    app.get(format!("/documents/{}", document.id))
        .acting_as(&owner)
        .with_cookies_from(&owner_session)
        .await
        .assert_inertia()
        .component("Documents/Show");
    Ok(())
}
