use app::mail::{InvitationEmail, ResetPassword};
use app::models::User;
use laravel::mail::{self, Message};
use laravel::testing::prelude::*;

fn smtp_application() -> Application {
    app::testing::configure()
        .with_envs([
            ("MAIL_MAILER", "smtp"),
            ("MAIL_HOST", "localhost"),
            ("MAIL_PORT", "587"),
            ("MAIL_ENCRYPTION", "starttls"),
            ("MAIL_USERNAME", "sandbox-test"),
            ("MAIL_PASSWORD", "sandbox-test-placeholder"),
        ])
        .create()
}

#[laravel::test(app = smtp_application)]
async fn invitations_and_password_resets_use_the_native_mail_queue(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let admin = User::factory().superadmin().create().await?;
    let invitation_recipient = "invitacion-smtp@example.test";

    app.post("/admin/invitations")
        .acting_as(&admin)
        .form([("email", invitation_recipient)])
        .await
        .assert_redirect_to("/admin/invitations");
    app.post("/forgot-password")
        .form([("email", admin.email.as_str())])
        .await
        .assert_redirect_to("/forgot-password");

    mail.assert_queued_times::<InvitationEmail>(1);
    mail.assert_queued_where::<InvitationEmail>(|email| {
        email.has_to(invitation_recipient)
            && email
                .html()
                .is_some_and(|html| html.contains("48 horas") && html.contains("FincaFlow"))
            && email.text().is_some_and(|text| text.contains(&email.mailable().url))
    });
    mail.assert_queued_times::<ResetPassword>(1);
    mail.assert_queued_where::<ResetPassword>(|email| {
        email.has_to(&admin.email)
            && email
                .html()
                .is_some_and(|html| html.contains("60 minutos") && html.contains(&admin.name))
            && email.text().is_some_and(|text| text.contains(&email.mailable().url))
    });
    Ok(())
}

fn plaintext_smtp_application() -> Application {
    app::testing::configure()
        .with_envs([
            ("MAIL_MAILER", "smtp"),
            ("MAIL_HOST", "localhost"),
            ("MAIL_PORT", "0"),
            ("MAIL_ENCRYPTION", "none"),
        ])
        .create()
}

#[laravel::test(app = plaintext_smtp_application)]
async fn smtp_refuses_plaintext_before_connecting() {
    let result = mail::to("destinatario@example.test")
        .send(Message::new().subject("Prueba").text("Mensaje"))
        .await;

    assert!(
        result
            .unwrap_err()
            .to_string()
            .contains("SMTP requires STARTTLS or implicit TLS")
    );
}
