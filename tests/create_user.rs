use laravel::testing::prelude::*;

#[laravel::test]
async fn the_console_can_create_a_local_account(app: Application) {
    app.command("user:create")
        .expects_question("Nombre", "Persona de prueba")
        .expects_question("Correo electrónico", "PRUEBA@example.test")
        .expects_password("Contraseña", "contraseña de prueba")
        .expects_password("Repite la contraseña", "contraseña de prueba")
        .await
        .assert_successful()
        .assert_error_output_contains("Cuenta creada.");

    app.post("/login")
        .form([("email", "prueba@example.test"), ("password", "contraseña de prueba")])
        .await
        .assert_redirect_to("/dashboard");
}
