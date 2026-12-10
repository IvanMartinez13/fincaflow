use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_sign_in_with_their_email_and_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let guest = app.get("/dashboard").await;
    let login = app
        .post("/login")
        .with_cookies_from(&guest)
        .form([("email", user.email.to_uppercase().as_str()), ("password", "password")])
        .await;

    login.assert_redirect_to("/dashboard").assert_authenticated_as(&user);
    app.get("/dashboard")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_inertia()
        .component("Dashboard")
        .equals("userName", &user.name)
        .equals("userEmail", &user.email);

    Ok(())
}

#[laravel::test]
async fn incorrect_credentials_are_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "incorrecta")])
        .await
        .assert_redirect_to("/login")
        .assert_invalid_messages(&[("email", "El correo electrónico o la contraseña no son correctos.")])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn email_and_password_are_required(app: Application) {
    app.post("/login")
        .from("/login")
        .form([("email", ""), ("password", "")])
        .await
        .assert_redirect_to("/login")
        .assert_invalid_messages(&[
            ("email", "Introduce tu correo electrónico."),
            ("password", "Introduce tu contraseña."),
        ]);
}

#[laravel::test]
async fn users_can_end_a_remembered_session(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let login = app
        .post("/login")
        .form([
            ("email", user.email.as_str()),
            ("password", "password"),
            ("remember", "true"),
        ])
        .await;
    login
        .assert_authenticated_as(&user)
        .assert_cookie_present("remember_web");
    let remember_cookie = login.cookie("remember_web").unwrap();

    app.get("/dashboard")
        .cookie("remember_web", &remember_cookie)
        .await
        .assert_ok()
        .assert_authenticated_as(&user);

    let logout = app.post("/logout").with_cookies_from(&login).await;
    logout
        .assert_redirect_to("/login")
        .assert_cookie_expired("remember_web")
        .assert_guest();
    app.get("/dashboard")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) {
    app.get("/")
        .follow_redirects()
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Login");
    app.get("/dashboard").await.assert_redirect_to("/login");
    app.post("/logout").await.assert_redirect_to("/login");
    app.get("/register").await.assert_not_found();
}

#[laravel::test]
async fn signed_in_users_are_redirected_to_the_dashboard(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for path in ["/login", "/forgot-password", "/reset-password/example"] {
        app.get(path).acting_as(&user).await.assert_redirect_to("/dashboard");
    }

    Ok(())
}

#[laravel::test]
async fn repeated_login_attempts_are_limited(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "incorrecta")])
            .await
            .assert_invalid(&["email"]);
    }

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_too_many_requests()
        .assert_header_present("retry-after")
        .assert_guest();

    app.travel(1.minutes());
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn login_rejects_cross_origin_posts_without_a_csrf_token(app: Application) {
    app.post("/login")
        .header("Sec-Fetch-Site", "cross-site")
        .form([("email", "invitado@example.test"), ("password", "password")])
        .await
        .assert_forbidden()
        .assert_header("x-csrf-error", "token-mismatch");
}
