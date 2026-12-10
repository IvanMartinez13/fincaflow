use app::mail::ResetPassword;
use app::models::User;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn reset_requests_return_the_same_message_for_known_and_unknown_accounts(
    app: Application,
) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    for email in [user.email.as_str(), "desconocido@example.test"] {
        app.post("/forgot-password")
            .form([("email", email)])
            .await
            .assert_redirect_to("/forgot-password")
            .assert_session_has(
                "status",
                "Si hay una cuenta con ese correo, recibirás un enlace para restablecer tu contraseña.",
            );
    }

    mail.assert_queued_times::<ResetPassword>(1);
    mail.assert_queued_where::<ResetPassword>(|email| {
        email.has_to(&user.email)
            && email.subject() == "Restablece tu contraseña de FincaFlow"
            && email.text().is_some_and(|text| text.contains(&email.mailable().url))
    });

    Ok(())
}

#[laravel::test]
async fn reset_requests_are_limited(app: Application) {
    let mail = mail::fake();

    for _ in 0..5 {
        app.post("/forgot-password")
            .form([("email", "desconocido@example.test")])
            .await
            .assert_redirect_to("/forgot-password");
    }

    app.post("/forgot-password")
        .form([("email", "otro@example.test")])
        .await
        .assert_too_many_requests();

    mail.assert_nothing_sent();
}

#[laravel::test]
async fn the_emailed_link_resets_the_password_once_and_invalidates_sessions(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let session = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;
    session.assert_authenticated_as(&user);

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect_to("/forgot-password");

    let emails = mail.queued::<ResetPassword>();
    let url = &emails[0].mailable().url;
    let token = url.split_once("/reset-password/").unwrap().1.split_once('?').unwrap().0;
    app.get(url)
        .await
        .assert_header("referrer-policy", "same-origin")
        .assert_inertia()
        .component("Auth/ResetPassword")
        .equals("reset.email", &user.email)
        .equals("reset.token", token);

    app.post("/reset-password")
        .from(url)
        .form([
            ("token", token),
            ("email", user.email.as_str()),
            ("password", "una contraseña nueva"),
            ("password_confirmation", "una contraseña distinta"),
        ])
        .await
        .assert_invalid(&["password"])
        .assert_session_missing("_old_input.token")
        .assert_session_missing("_old_input.password");

    let form = [
        ("token", token),
        ("email", user.email.as_str()),
        ("password", "una contraseña nueva"),
        ("password_confirmation", "una contraseña nueva"),
    ];
    app.post("/reset-password")
        .from(url)
        .form(form)
        .await
        .assert_redirect_to("/login")
        .assert_session_has("status", "Tu contraseña se ha actualizado.")
        .assert_guest();

    app.get("/dashboard")
        .with_cookies_from(&session)
        .await
        .assert_redirect_to("/login");
    app.get(url)
        .await
        .assert_inertia()
        .component("Auth/ResetPassword")
        .equals("reset", ());
    app.post("/reset-password")
        .from(url)
        .form(form)
        .await
        .assert_invalid(&["email"]);
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_invalid(&["email"]);
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "una contraseña nueva")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}
