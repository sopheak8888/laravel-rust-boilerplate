use laravel::auth::{Access, Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Permission, Role};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub role_id: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub role: BelongsTo<Option<Role>>,
}

impl User {
    pub async fn permissions(&self) -> laravel::Result<Vec<Permission>> {
        let Some(role_id) = self.role_id else {
            return Ok(Vec::new());
        };

        let role = Role::find(role_id).await?;

        Ok(role.map(|role| role.permissions.0).unwrap_or_default())
    }

    pub async fn has_permission(&self, permission: Permission) -> laravel::Result<bool> {
        Ok(self.permissions().await?.contains(&permission))
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.has_permission(Permission::ViewUsers).await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.has_permission(Permission::CreateUsers).await
    }

    pub async fn update(user: &User, target: &User) -> laravel::Result<bool> {
        Self::may_change(user, target, Permission::UpdateUsers).await
    }

    pub async fn delete(user: &User, target: &User) -> laravel::Result<Access> {
        if user.id == target.id {
            return Ok(Access::deny("You cannot delete your own account."));
        }

        Ok(if Self::may_change(user, target, Permission::DeleteUsers).await? {
            Access::allow()
        } else {
            Access::deny("You cannot delete this user.")
        })
    }
}

impl UserPolicy {
    /// Only role managers may change other role managers...
    async fn may_change(
        user: &User,
        target: &User,
        permission: Permission,
    ) -> laravel::Result<bool> {
        let permissions = user.permissions().await?;

        if !permissions.contains(&permission) {
            return Ok(false);
        }

        Ok(permissions.contains(&Permission::ManageRoles)
            || !target.has_permission(Permission::ManageRoles).await?)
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

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
