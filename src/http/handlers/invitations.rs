use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::invitations::{self, Scope};
use crate::http::{active_organization, workspace::Workspace};
use crate::models::{MembershipRole, OrganizationMembershipPolicy, User};

use super::supported_id;

#[laravel::input]
#[validate(authenticated)]
pub struct PlatformInvitation {
    #[transform(lowercase)]
    #[validate(required.message("Introduce el correo de la persona invitada."), email.message("Introduce un correo válido."),
        max_length(255).message("El correo es demasiado largo."))]
    email: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct TeamInvitation {
    #[transform(lowercase)]
    #[validate(required.message("Introduce el correo de la persona invitada."), email.message("Introduce un correo válido."),
        max_length(255).message("El correo es demasiado largo."))]
    email: String,
    #[validate(invalid = "Selecciona un rol válido.")]
    role: MembershipRole,
}

pub async fn index_admin() -> laravel::Result<Page> {
    let invitations = Scope::Platform.page(false).await?;
    Ok(inertia::render(
        "Admin/Invitations",
        props! { invitations => invitations },
    ))
}

pub async fn store_admin(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<PlatformInvitation>,
) -> laravel::Result<Redirect> {
    invitations::issue(&user, Scope::Platform, &input.email, None).await?;
    Ok(redirect!(index_admin).with("status", "Invitación enviada a la cola de correo."))
}

pub async fn destroy_admin(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<Redirect> {
    invitations::cancel(&user, Scope::Platform, supported_id(id)?).await?;
    Ok(redirect!(index_admin).with("status", "Invitación cancelada."))
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Params(slug): Params<String>,
) -> laravel::Result<Page> {
    let active = active_organization::require(&user, &session, &slug).await?;
    user.authorize(
        OrganizationMembershipPolicy::invite,
        (&active, &MembershipRole::Employee),
    )
    .await?;
    let workspace = Workspace::load(&user, Some(&active)).await?;
    let owner = active.role == MembershipRole::Owner;
    let invitations = Scope::Organization(active.organization_id).page(!owner).await?;

    Ok(inertia::render(
        "Organizations/Invitations",
        props! {
            invitations => invitations,
            organization => serde_json::json!({ "name": active.organization.name, "slug": slug }),
            owner => owner,
            workspace => workspace,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Params(slug): Params<String>,
    Valid(input): Valid<TeamInvitation>,
) -> laravel::Result<Redirect> {
    let active = active_organization::require(&user, &session, &slug).await?;
    invitations::issue(
        &user,
        Scope::Organization(active.organization_id),
        &input.email,
        Some(input.role),
    )
    .await?;

    Ok(redirect!(index, slug).with("status", "Invitación enviada a la cola de correo."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    session: Session,
    Params((slug, id)): Params<(String, u64)>,
) -> laravel::Result<Redirect> {
    let active = active_organization::require(&user, &session, &slug).await?;
    invitations::cancel(&user, Scope::Organization(active.organization_id), supported_id(id)?).await?;
    Ok(redirect!(index, slug).with("status", "Invitación cancelada."))
}
