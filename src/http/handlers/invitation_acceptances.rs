use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::invitations;
use crate::models::{Organization, User};

use super::dashboard;

#[laravel::query]
pub struct InvitationLink {
    token: Option<String>,
}

#[laravel::input]
#[validate(anyone)]
pub struct AcceptInvitation {
    #[validate(max_length(255).message("El nombre es demasiado largo."))]
    name: Option<String>,
    #[validate(password(min = 12).message("Usa al menos 12 caracteres."), confirmed.message("Las contraseñas no coinciden."),
        invalid = "Introduce una contraseña válida de hasta 72 bytes.")]
    password: Option<Password>,
}

pub async fn show(auth: Auth<User>, Query(link): Query<InvitationLink>) -> laravel::Result<Page> {
    let token = link.token.unwrap_or_default();
    let Some(invitation) = invitations::find_valid(&token).await? else {
        return Ok(inertia::render(
            "Auth/Invitation",
            props! { invitation => None::<Value> },
        ));
    };
    let signed_in = auth.user().await?;
    let account = User::query().filter(User::email.eq(&invitation.email)).first().await?;
    let mode = match (account, signed_in) {
        (Some(account), _) if !account.is_active => "inactive",
        (Some(account), Some(signed_in)) if account.id == signed_in.id => "accept",
        (_, Some(_)) => "switch",
        (Some(_), None) => "login",
        (None, None) => "register",
    };
    let organization = match invitation.organization_id {
        Some(id) => Organization::find(id).await?.map(|organization| organization.name),
        None => None,
    };
    Ok(inertia::render(
        "Auth/Invitation",
        props! {
            invitation => json!({
                "email": invitation.email,
                "organization": organization,
                "token": token,
                "mode": mode,
            }),
        },
    ))
}

pub async fn continue_after_login(Query(link): Query<InvitationLink>) -> Redirect {
    redirect!(show, token = link.token.unwrap_or_default())
}

pub async fn store(
    auth: Auth<User>,
    inertia: Inertia,
    Query(link): Query<InvitationLink>,
    Valid(input): Valid<AcceptInvitation>,
) -> laravel::Result<Redirect> {
    let signed_in = auth.user().await?;
    let user = invitations::accept(
        &link.token.unwrap_or_default(),
        signed_in.as_ref(),
        input.name.as_deref(),
        input.password.as_ref(),
    )
    .await?;
    if signed_in.is_none() {
        auth.login(&user).await?;
        inertia.clear_history();
    }

    Ok(redirect!(dashboard::show).with("status", "Invitación aceptada."))
}
