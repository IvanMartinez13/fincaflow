use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use super::administration;
use crate::models::{MembershipRole, MembershipStatus, Organization, OrganizationMembership, OrganizationStatus, User};

pub async fn create_with_owner(name: &str, slug: &str, owner: &User) -> laravel::Result<Organization> {
    db::transaction(async |_| {
        administration::lock().await?;
        create_organization(name, slug, OrganizationStatus::Active, owner).await
    })
    .await
}

pub async fn create_as_admin(
    actor: &User,
    name: &str,
    slug: &str,
    status: OrganizationStatus,
    email: &str,
) -> laravel::Result<Organization> {
    let result = db::transaction(async |_| {
        administration::lock().await?;
        administration::authorize(actor).await?;
        let owner = owner_by_email(email).await?;
        create_organization(name, slug, status, &owner).await
    })
    .await;

    unique_slug(result)
}

pub async fn update(
    actor: &User,
    id: u64,
    name: &str,
    slug: &str,
    status: OrganizationStatus,
    owner_email: Option<&str>,
) -> laravel::Result<()> {
    let result = db::transaction(async |_| {
        administration::lock().await?;
        administration::authorize(actor).await?;
        let mut organization = Organization::query()
            .filter(Organization::id.eq(id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;

        if let Some(email) = owner_email {
            let owner = owner_by_email(email).await?;
            assign_owner(&organization, &owner).await?;
        }
        if status == OrganizationStatus::Active
            && !organization
                .memberships()
                .filter(
                    OrganizationMembership::role.eq(MembershipRole::Owner)
                        & OrganizationMembership::status.eq(MembershipStatus::Active),
                )
                .has_where(OrganizationMembership::user, User::is_active.eq(true))
                .exists()
                .await?
        {
            invalid!(owner_email => "La organización debe tener un titular activo para poder activarse.");
        }
        update!(organization {
            name: name,
            slug: slug,
            status: status
        })
        .await?;
        Ok(())
    })
    .await;

    unique_slug(result)
}

async fn create_organization(
    name: &str,
    slug: &str,
    status: OrganizationStatus,
    owner: &User,
) -> laravel::Result<Organization> {
    if User::find(owner.id).await?.is_some_and(|user| !user.is_active) {
        invalid!(owner_email => "La persona titular debe tener una cuenta activa.");
    }
    let organization = create!(Organization {
        name: name,
        slug: slug,
        status: status
    })
    .await?;
    assign_owner(&organization, owner).await?;
    Ok(organization)
}

async fn assign_owner(organization: &Organization, owner: &User) -> laravel::Result<()> {
    if let Some(mut membership) = organization
        .memberships()
        .filter(OrganizationMembership::user_id.eq(owner.id))
        .first()
        .await?
    {
        update!(membership {
            role: MembershipRole::Owner,
            status: MembershipStatus::Active
        })
        .await?;
    } else {
        create!(OrganizationMembership {
            organization: organization,
            user: owner,
            role: MembershipRole::Owner,
            status: MembershipStatus::Active,
        })
        .await?;
    }

    Ok(())
}

async fn owner_by_email(email: &str) -> laravel::Result<User> {
    let Some(owner) = User::query()
        .filter(User::email.eq(email) & User::is_active.eq(true))
        .first()
        .await?
    else {
        invalid!(owner_email => "La persona titular debe tener una cuenta activa.");
    };
    Ok(owner)
}

fn unique_slug<T>(result: laravel::Result<T>) -> laravel::Result<T> {
    if result.as_ref().is_err_and(db::is_unique_violation) {
        invalid!(slug => "Ya existe una organización con ese identificador.");
    }
    result
}
