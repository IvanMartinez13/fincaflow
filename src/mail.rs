use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "Restablece tu contraseña de FincaFlow")]
pub struct ResetPassword {
    pub url: String,
    pub name: String,
    pub year: i16,
}

#[derive(Mailable)]
#[mail(subject = "Te han invitado a FincaFlow")]
pub struct InvitationEmail {
    pub url: String,
    pub inviter: String,
    pub organization: Option<String>,
    pub role: Option<String>,
    pub year: i16,
}

#[derive(Mailable)]
#[mail(subject = "Incidencia asignada: {reference}")]
pub struct IncidentAssigned {
    pub reference: String,
    pub title: String,
    pub description: String,
    pub community: String,
    pub priority: String,
    pub url: String,
    pub year: i16,
}
