use app::http::handlers::dashboard;
use app::models::{Permission, Role, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_without_a_role_see_no_administration_data(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(route!(dashboard::show)?)
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Dashboard")
        .equals("recentUsers", json!(null))
        .equals("roles", json!(null));

    Ok(())
}

#[laravel::test]
async fn administrators_see_users_and_roles(app: Application) -> laravel::Result<()> {
    let role = Role::factory().with_permissions(&Permission::ALL).create().await?;
    let user = create!(User::factory() { role_id: role.id }).await?;

    app.get(route!(dashboard::show)?)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("recentUsers.0.email", &user.email)
        .missing("recentUsers.0.password")
        .equals("roles.0.users_count", 1);

    Ok(())
}
