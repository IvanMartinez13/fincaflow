use laravel::db;
use laravel::model::create;

use crate::models::{MembershipRole, MembershipStatus, Organization, OrganizationMembership, OrganizationStatus, User};

pub async fn create_with_owner(name: &str, slug: &str, owner: &User) -> laravel::Result<Organization> {
    db::transaction(async |_| {
        let organization = create!(Organization {
            name: name,
            slug: slug,
            status: OrganizationStatus::Active
        })
        .await?;
        create!(OrganizationMembership {
            organization: &organization,
            user: owner,
            role: MembershipRole::Owner,
            status: MembershipStatus::Active,
        })
        .await?;

        Ok(organization)
    })
    .await
}
