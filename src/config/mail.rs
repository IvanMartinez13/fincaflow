use laravel::config::{Config, Env};
use laravel::container::Registrar;
use smtp_for_laravel::{DRIVER, Encryption, Security, SmtpMailer, SmtpTransport};

pub(crate) fn configure(config: &mut Config, env: &Env) {
    let mut mailer = SmtpMailer::from_env(env);
    if mailer.encryption == Encryption::Auto {
        // The upstream automatic mode allows plaintext on loopback.
        mailer.encryption = Encryption::Tls;
    }

    config.mail.add_mailer(DRIVER, mailer);
}

pub(crate) fn register(app: &mut Registrar) {
    app.mail().extend(DRIVER, async |_app, definition| {
        let mailer = definition.settings::<SmtpMailer>()?.clone();
        if !matches!(mailer.security(), Security::StartTlsRequired | Security::Tls) {
            return Err(laravel::Error::msg("SMTP requires STARTTLS or implicit TLS"));
        }

        SmtpTransport::new(mailer).map_err(|error| laravel::Error::new(500, error))
    });
}
