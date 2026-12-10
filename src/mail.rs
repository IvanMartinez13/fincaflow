use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "Restablece tu contraseña de FincaFlow")]
pub struct ResetPassword {
    pub url: String,
}

#[derive(Mailable)]
#[mail(subject = "Te han invitado a FincaFlow")]
pub struct InvitationEmail {
    pub url: String,
}
