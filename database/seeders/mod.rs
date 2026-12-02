use laravel::db::{Json, seeder};
use laravel::model::{create, update};

use crate::models::{Permission, Role, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let administrator = Role::update_or_create(
        Role::name.eq("Administrator"),
        create!(Role { permissions: Json(Permission::ALL.to_vec()), .. }),
    )
    .await?;

    let mut user = User::first_or_create(
        User::email.eq("test@example.com"),
        create!(User::factory() { name: "Test User", email: "test@example.com" }),
    )
    .await?;

    update!(user { role_id: administrator.id }).await?;

    Ok(())
}
