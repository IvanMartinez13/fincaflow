use app::mail::InvitationEmail;
use app::models::{Invitation, MembershipRole, Organization, OrganizationMembership, User};
use laravel::testing::prelude::*;
use laravel::{mail, model::update};

#[laravel::test]
async fn a_global_invitation_creates_exactly_one_account_and_stores_only_a_digest(
    app: Application,
) -> laravel::Result<()> {
    let mail = mail::fake();
    let admin = User::factory().superadmin().create().await?;
    let email = "alta@example.test";
    let fields = [
        ("name", "Persona invitada"),
        ("password", "Una clave de prueba segura"),
        ("password_confirmation", "Una clave de prueba segura"),
    ];
    app.post("/admin/invitations")
        .acting_as(&admin)
        .form([("email", email)])
        .await
        .assert_redirect_to("/admin/invitations");
    app.post("/admin/invitations")
        .acting_as(&admin)
        .form([("email", email)])
        .await
        .assert_invalid(&["email"]);
    mail.assert_queued_times::<InvitationEmail>(1);
    let queued = mail.queued::<InvitationEmail>();
    let url = &queued[0].mailable().url;
    let token = url.split_once("?token=").unwrap().1;
    let invitation = Invitation::query().first().await?.unwrap();
    assert_eq!(invitation.token_digest.len(), 64);
    assert_ne!(invitation.token_digest, token);

    app.get("/admin/invitations")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .missing("invitations.data.0.token_digest")
        .equals("invitations.data.0.status", "pending");
    app.get(url)
        .await
        .assert_inertia()
        .equals("invitation.mode", "register")
        .equals("invitation.email", email);
    let accepted = app.post(url).form(fields).await;
    accepted.assert_redirect_to("/dashboard").assert_authenticated();
    app.post(url).form(fields).await.assert_not_found();
    app.assert_database_count("users", 2).await;
    app.assert_database_empty("organization_memberships").await;
    let person = User::query().filter(User::email.eq(email)).first().await?.unwrap();
    assert!(!person.is_superadmin);
    Ok(())
}

#[laravel::test]
async fn expiry_cancellation_and_resend_invalidate_old_links(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let admin = User::factory().superadmin().create().await?;
    app.post("/admin/invitations")
        .acting_as(&admin)
        .form([("email", "caduca@example.test")])
        .await
        .assert_redirect();
    let invitation = Invitation::query().first().await?.unwrap();
    let urls = mail.queued::<InvitationEmail>();
    let old = &urls[0].mailable().url;
    app.travel(49.hours());
    app.get(old).await.assert_inertia().equals("invitation", ());
    app.post(old).await.assert_not_found();

    app.post(format!("/admin/invitations/{}/resends", invitation.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/invitations");
    let urls = mail.queued::<InvitationEmail>();
    let new = &urls[1].mailable().url;
    assert_ne!(old, new);
    app.get(new)
        .await
        .assert_inertia()
        .equals("invitation.mode", "register");
    app.get(old).await.assert_inertia().equals("invitation", ());
    app.delete(format!("/admin/invitations/{}", invitation.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/invitations");
    app.post(new).await.assert_not_found();
    app.get("/admin/invitations")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("invitations.data.0.status", "cancelled");
    Ok(())
}

#[laravel::test]
async fn a_team_invitation_requires_the_matching_account_and_cannot_cross_organizations(
    app: Application,
) -> laravel::Result<()> {
    let mail = mail::fake();
    let organization = Organization::factory().create().await?;
    let foreign = Organization::factory().create().await?;
    let admin = User::factory().create().await?;
    let recipient = User::factory().create().await?;
    let mut membership = OrganizationMembership::factory()
        .role(MembershipRole::Admin)
        .for_(OrganizationMembership::user, &admin)
        .for_(OrganizationMembership::organization, &organization)
        .create()
        .await?;
    let path = format!("/organizations/{}/invitations", organization.slug);
    let session = json!({ "active_organization_id": organization.id });

    app.post(&path)
        .acting_as(&admin)
        .with_session(session.clone())
        .form([("email", recipient.email.as_str()), ("role", "owner")])
        .await
        .assert_forbidden();
    app.post(format!("/organizations/{}/invitations", foreign.slug))
        .acting_as(&admin)
        .with_session(session.clone())
        .form([("email", recipient.email.as_str()), ("role", "manager")])
        .await
        .assert_not_found();
    app.post(&path)
        .acting_as(&admin)
        .with_session(session.clone())
        .form([("email", recipient.email.as_str()), ("role", "manager")])
        .await
        .assert_redirect_to(&path);

    let queued = mail.queued::<InvitationEmail>();
    let url = &queued[0].mailable().url;
    app.get(url).await.assert_inertia().equals("invitation.mode", "login");
    app.post(url).acting_as(&admin).await.assert_invalid(&["invitation"]);
    update!(membership {
        role: MembershipRole::Employee
    })
    .await?;
    app.post(url).acting_as(&recipient).await.assert_forbidden();
    update!(membership {
        role: MembershipRole::Admin
    })
    .await?;
    app.post(url)
        .acting_as(&recipient)
        .await
        .assert_redirect_to("/dashboard");
    app.post(url).acting_as(&recipient).await.assert_not_found();
    let assigned = recipient.organization_memberships().first().await?.unwrap();
    assert_eq!(assigned.organization_id, organization.id);
    assert_eq!(assigned.role, MembershipRole::Manager);
    Ok(())
}

#[laravel::test]
async fn tenant_registration_uses_only_the_recipient_scope_and_role_stored_on_the_invitation(
    app: Application,
) -> laravel::Result<()> {
    let mail = mail::fake();
    let organization = Organization::factory().create().await?;
    let owner = User::factory().create().await?;
    OrganizationMembership::factory()
        .role(MembershipRole::Owner)
        .for_(OrganizationMembership::organization, &organization)
        .for_(OrganizationMembership::user, &owner)
        .create()
        .await?;
    let path = format!("/organizations/{}/invitations", organization.slug);
    let email = "alta-equipo@example.test";
    app.post(&path)
        .acting_as(&owner)
        .with_session(json!({ "active_organization_id": organization.id }))
        .form([("email", email), ("role", "employee")])
        .await
        .assert_redirect_to(&path);
    let invitation = Invitation::query()
        .filter(Invitation::email.eq(email))
        .first()
        .await?
        .unwrap();
    let error = laravel::model::create!(Invitation {
        organization_id: Some(organization.id),
        inviter_id: owner.id,
        email: email,
        role: Some(MembershipRole::Owner),
        token_digest: "different-digest",
        expires_at: invitation.expires_at,
    })
    .await
    .unwrap_err();
    assert!(laravel::db::is_unique_violation(&error));

    let queued = mail.queued::<InvitationEmail>();
    let url = &queued[0].mailable().url;
    app.post(url)
        .form([
            ("name", "Persona invitada"),
            ("password", "Una clave de prueba segura"),
            ("password_confirmation", "Una clave de prueba segura"),
            ("email", "otro@example.test"),
            ("role", "owner"),
            ("is_superadmin", "true"),
        ])
        .await
        .assert_redirect_to("/dashboard");
    let person = User::query().filter(User::email.eq(email)).first().await?.unwrap();
    assert!(!person.is_superadmin);
    let membership = person.organization_memberships().first().await?.unwrap();
    assert_eq!(membership.organization_id, organization.id);
    assert_eq!(membership.role, MembershipRole::Employee);
    Ok(())
}
