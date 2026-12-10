use laravel::db;
use laravel::hash::Password;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::{mail, time::ToSpan};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::mail::InvitationEmail;
use crate::models::{
    Invitation, MembershipRole, MembershipStatus, Organization, OrganizationMembership, OrganizationMembershipPolicy,
    User, UserPolicy,
};

use super::{administration, organization_memberships};

#[derive(Clone, Copy)]
pub enum Scope {
    Platform,
    Organization(u64),
}

impl Scope {
    fn organization_id(self) -> Option<u64> {
        match self {
            Self::Platform => None,
            Self::Organization(id) => Some(id),
        }
    }

    fn query(self) -> db::Builder<Invitation> {
        Invitation::query().filter(Invitation::organization_id.eq(self.organization_id()))
    }

    pub async fn page(self, limited_roles: bool) -> laravel::Result<laravel::pagination::SimplePaginator<Value>> {
        let now = laravel::now();
        Ok(self
            .query()
            .filter(limited_roles.then(|| Invitation::role.is_in([MembershipRole::Manager, MembershipRole::Employee])))
            .order_by(Invitation::id.desc())
            .simple_paginate(15)
            .await?
            .map(|invitation| {
                json!({
                    "id": invitation.id.to_string(),
                    "email": invitation.email,
                    "role": invitation.role,
                    "status": invitation.status(now.timestamp()),
                    "expiresAt": invitation.expires_at,
                })
            }))
    }
}

pub async fn issue(actor: &User, scope: Scope, email: &str, role: Option<MembershipRole>) -> laravel::Result<()> {
    let token = laravel::str::random(64);
    db::transaction(async |_| {
        administration::lock().await?;
        administration::current_actor(actor).await?;
        authorize(actor.id, scope, role, email).await?;
        let existing = User::query().filter(User::email.eq(email)).first().await?;
        if existing.as_ref().is_some_and(|user| !user.is_active) {
            invalid!(email => "La cuenta está desactivada.");
        }
        match (scope, existing.as_ref()) {
            (Scope::Platform, Some(_)) => invalid!(email => "Ese correo ya tiene una cuenta en FincaFlow."),
            (Scope::Organization(id), Some(user))
                if OrganizationMembership::query()
                    .filter(
                        OrganizationMembership::organization_id.eq(id)
                            & OrganizationMembership::user_id.eq(user.id)
                            & OrganizationMembership::status.eq(MembershipStatus::Active),
                    )
                    .exists()
                    .await? =>
            {
                invalid!(email => "La persona ya pertenece a esta organización.")
            }
            _ => {}
        }

        let now = laravel::now();
        if let Some(mut pending) = scope
            .query()
            .filter(
                Invitation::email.eq(email) & Invitation::accepted_at.is_null() & Invitation::cancelled_at.is_null(),
            )
            .first()
            .await?
        {
            if pending.expires_at > now.timestamp() {
                invalid!(email => "Ya hay una invitación pendiente para ese correo.");
            }
            authorize(actor.id, scope, pending.role, email).await?;
            update!(pending {
                cancelled_at: Some(now.timestamp())
            })
            .await?;
        }

        create!(Invitation {
            organization_id: scope.organization_id(),
            inviter_id: actor.id,
            email: email,
            role: role,
            token_digest: digest(&token),
            expires_at: now + 48.hours(),
        })
        .await?;
        Ok(())
    })
    .await?;
    deliver(email, &token, actor, scope, role).await
}

pub async fn resend(actor: &User, scope: Scope, id: u64) -> laravel::Result<()> {
    let token = laravel::str::random(64);
    let (email, role) = db::transaction(async |_| {
        administration::lock().await?;
        administration::current_actor(actor).await?;
        let mut invitation = open_by_id(scope, id).await?;
        authorize(actor.id, scope, invitation.role, &invitation.email).await?;
        update!(invitation {
            inviter_id: actor.id,
            token_digest: digest(&token),
            expires_at: laravel::now() + 48.hours(),
        })
        .await?;
        Ok((invitation.email, invitation.role))
    })
    .await?;
    deliver(&email, &token, actor, scope, role).await
}

pub async fn cancel(actor: &User, scope: Scope, id: u64) -> laravel::Result<()> {
    db::transaction(async |_| {
        administration::lock().await?;
        administration::current_actor(actor).await?;
        let mut invitation = open_by_id(scope, id).await?;
        authorize(actor.id, scope, invitation.role, &invitation.email).await?;
        update!(invitation {
            cancelled_at: Some(laravel::now())
        })
        .await?;
        Ok(())
    })
    .await
}

pub async fn find_valid(token: &str) -> laravel::Result<Option<Invitation>> {
    if token.len() != 64 || !token.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
        return Ok(None);
    }

    Invitation::query()
        .filter(
            Invitation::token_digest.eq(digest(token))
                & Invitation::expires_at.gt(laravel::now())
                & Invitation::accepted_at.is_null()
                & Invitation::cancelled_at.is_null(),
        )
        .first()
        .await
}

pub async fn accept(
    token: &str,
    signed_in: Option<&User>,
    name: Option<&str>,
    password: Option<&Password>,
) -> laravel::Result<User> {
    db::transaction(async |_| {
        administration::lock().await?;
        let mut invitation = find_valid(token).await?.or_abort(404)?;
        let scope = invitation.organization_id.map_or(Scope::Platform, Scope::Organization);
        authorize(invitation.inviter_id, scope, invitation.role, &invitation.email).await?;

        let existing = User::query().filter(User::email.eq(&invitation.email)).first().await?;
        let user = match (existing, signed_in) {
            (Some(user), Some(session_user))
                if user.is_active
                    && user.id == session_user.id
                    && user.session_generation == session_user.session_generation =>
            {
                user
            }
            (Some(_), _) | (None, Some(_)) => {
                invalid!(invitation => "Inicia sesión con la cuenta del correo invitado.");
            }
            (None, None) => {
                let Some(name) = name.filter(|name| !name.trim().is_empty()) else {
                    invalid!(name => "Introduce tu nombre.");
                };
                let Some(password) = password else {
                    invalid!(password => "Introduce una contraseña.");
                };
                create!(User {
                    name: name,
                    email: &invitation.email,
                    email_verified_at: laravel::now(),
                    password: password,
                })
                .await?
            }
        };

        if let (Scope::Organization(organization_id), Some(role)) = (scope, invitation.role) {
            let existing = OrganizationMembership::query()
                .filter(
                    OrganizationMembership::organization_id.eq(organization_id)
                        & OrganizationMembership::user_id.eq(user.id),
                )
                .first()
                .await?;
            if let Some(mut membership) = existing {
                if membership.status != MembershipStatus::Active {
                    update!(membership {
                        role: role,
                        status: MembershipStatus::Active
                    })
                    .await?;
                }
            } else {
                create!(OrganizationMembership {
                    organization_id: organization_id,
                    user: &user,
                    role: role,
                    status: MembershipStatus::Active,
                })
                .await?;
            }
        }

        update!(invitation {
            accepted_at: Some(laravel::now())
        })
        .await?;
        Ok(user)
    })
    .await
}

async fn open_by_id(scope: Scope, id: u64) -> laravel::Result<Invitation> {
    scope
        .query()
        .filter(Invitation::id.eq(id) & Invitation::accepted_at.is_null() & Invitation::cancelled_at.is_null())
        .first()
        .await?
        .or_abort(404)
}

async fn authorize(actor_id: u64, scope: Scope, role: Option<MembershipRole>, email: &str) -> laravel::Result<()> {
    match (scope, role) {
        (Scope::Platform, None) => {
            let user = User::find(actor_id).await?.or_abort(403)?;
            user.authorize(UserPolicy::administer, ()).await
        }
        (Scope::Organization(id), Some(role)) => {
            let organization = organization_memberships::locked_organization(id).await?;
            let (user, actor) = organization_memberships::active_actor(actor_id, &organization).await?;
            user.authorize(OrganizationMembershipPolicy::invite, (&actor, &role))
                .await?;
            if let Some(recipient) = organization
                .memberships()
                .has_where(OrganizationMembership::user, User::email.eq(email))
                .first()
                .await?
                && recipient.status == MembershipStatus::Inactive
            {
                user.authorize(OrganizationMembershipPolicy::invite, (&actor, &recipient.role))
                    .await?;
            }
            Ok(())
        }
        _ => Err(laravel::abort(400)),
    }
}

fn digest(token: &str) -> String {
    use std::fmt::Write;
    let mut encoded = String::with_capacity(64);
    for byte in Sha256::digest(token.as_bytes()) {
        write!(encoded, "{byte:02x}").expect("writing to a String cannot fail");
    }
    encoded
}

async fn deliver(
    email: &str,
    token: &str,
    actor: &User,
    scope: Scope,
    role: Option<MembershipRole>,
) -> laravel::Result<()> {
    let config = laravel::config();
    let base = config.app.url.trim_end_matches('/');
    let url = format!("{base}/invitations/accept?token={token}");
    let organization = match scope {
        Scope::Platform => None,
        Scope::Organization(id) => Some(Organization::find_or_fail(id).await?.name),
    };
    let role = role.map(|role| {
        match role {
            MembershipRole::Owner => "Titular",
            MembershipRole::Admin => "Administrador",
            MembershipRole::Manager => "Gestor",
            MembershipRole::Employee => "Empleado",
        }
        .to_owned()
    });
    mail::to(mail::Address::new(email))
        .queue(InvitationEmail {
            url,
            inviter: actor.name.clone(),
            organization,
            role,
            year: laravel::now().year(),
        })
        .await
}
