use laravel::auth::policy;
use laravel::db::Json;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
pub enum Permission {
    #[serde(rename = "users.view")]
    ViewUsers,
    #[serde(rename = "users.create")]
    CreateUsers,
    #[serde(rename = "users.update")]
    UpdateUsers,
    #[serde(rename = "users.delete")]
    DeleteUsers,
    #[serde(rename = "roles.manage")]
    ManageRoles,
}

impl Permission {
    pub const ALL: [Self; 5] = [
        Self::ViewUsers,
        Self::CreateUsers,
        Self::UpdateUsers,
        Self::DeleteUsers,
        Self::ManageRoles,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::ViewUsers => "View users",
            Self::CreateUsers => "Register users",
            Self::UpdateUsers => "Edit users",
            Self::DeleteUsers => "Delete users",
            Self::ManageRoles => "Manage and assign roles",
        }
    }
}

#[model]
pub struct Role {
    pub id: i64,
    pub name: String,
    pub permissions: Json<Vec<Permission>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub users: HasMany<User>,
}

pub struct RolePolicy;

#[policy]
impl RolePolicy {
    pub async fn manage(user: &User) -> laravel::Result<bool> {
        user.has_permission(Permission::ManageRoles).await
    }
}

#[factory(Role)]
pub struct RoleFactory;

impl RoleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Role> {
        create!(Role {
            name: fake.unique().name(),
            permissions: Json(Vec::<Permission>::new()),
        })
    }

    pub fn with_permissions(self, permissions: &[Permission]) -> Self {
        let permissions = Json(permissions.to_vec());

        self.state(move |role, _| role.permissions(&permissions))
    }
}
