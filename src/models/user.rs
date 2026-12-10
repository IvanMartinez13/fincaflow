use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use serde::{Deserialize, Serialize};

use super::OrganizationMembership;

#[model]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub is_active: bool,
    #[default]
    pub is_superadmin: bool,
    #[default]
    #[serde(skip)]
    pub session_generation: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub organization_memberships: HasMany<OrganizationMembership>,
}

// Keep existing numeric session identities valid until the account is revoked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SessionIdentity {
    Initial(u64),
    Renewed { id: u64, generation: i64 },
}

impl SessionIdentity {
    pub fn parts(&self) -> (u64, i64) {
        match *self {
            Self::Initial(id) => (id, 0),
            Self::Renewed { id, generation } => (id, generation),
        }
    }
}

impl Authenticatable for User {
    type Id = SessionIdentity;

    fn auth_id(&self) -> Self::Id {
        if self.session_generation == 0 {
            SessionIdentity::Initial(self.id)
        } else {
            SessionIdentity::Renewed {
                id: self.id,
                generation: self.session_generation,
            }
        }
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        Some(&self.password)
    }

    fn remember_token(&self) -> Option<&str> {
        self.remember_token.as_ref().map(RememberToken::as_str)
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn administer(user: &User) -> bool {
        user.is_active && user.is_superadmin
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn superadmin(self) -> Self {
        self.state(|user, _| user.is_superadmin(true))
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
