use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "Restablece tu contraseña de FincaFlow")]
pub struct ResetPassword {
    pub url: String,
}
