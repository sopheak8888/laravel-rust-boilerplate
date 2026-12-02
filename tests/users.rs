use app::http::handlers::{sessions, users};
use app::models::{Permission, Role, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn user_with(permissions: &[Permission]) -> laravel::Result<User> {
    let role = Role::factory().with_permissions(permissions).create().await?;

    create!(User::factory() { role_id: role.id }).await
}

#[laravel::test]
async fn guests_must_log_in(app: Application) -> laravel::Result<()> {
    app.get(route!(users::index)?)
        .await
        .assert_redirect_to(route!(sessions::create)?);

    Ok(())
}

#[laravel::test]
async fn users_without_permission_are_forbidden(app: Application) -> laravel::Result<()> {
    let actor = User::factory().create().await?;
    let target = User::factory().create().await?;

    app.get(route!(users::index)?).acting_as(&actor).await.assert_forbidden();
    app.get(route!(users::create)?).acting_as(&actor).await.assert_forbidden();
    app.post(route!(users::store)?)
        .acting_as(&actor)
        .form([("name", "Taylor")])
        .await
        .assert_forbidden();
    app.put(route!(users::update, &target)?)
        .acting_as(&actor)
        .form([("name", "Taylor")])
        .await
        .assert_forbidden();
    app.delete(route!(users::destroy, &target)?)
        .acting_as(&actor)
        .await
        .assert_forbidden();

    app.assert_model_exists(&target).await;

    Ok(())
}

#[laravel::test]
async fn the_index_lists_users(app: Application) -> laravel::Result<()> {
    let actor = user_with(&[Permission::ViewUsers]).await?;

    app.get(route!(users::index)?)
        .acting_as(&actor)
        .await
        .assert_inertia()
        .component("Users/Index")
        .equals("users.data.0.email", &actor.email)
        .missing("users.data.0.password");

    Ok(())
}

#[laravel::test]
async fn role_managers_can_register_a_user_with_a_role(app: Application) -> laravel::Result<()> {
    let actor = user_with(&[
        Permission::ViewUsers,
        Permission::CreateUsers,
        Permission::ManageRoles,
    ])
    .await?;
    let role = Role::factory().create().await?;

    app.post(route!(users::store)?)
        .acting_as(&actor)
        .form([
            ("name", "Taylor"),
            ("email", "Taylor@Example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
            ("role_id", role.id.to_string().as_str()),
        ])
        .await
        .assert_redirect_to(route!(users::index)?);

    app.assert_database_has(
        "users",
        json!({ "email": "taylor@example.com", "role_id": role.id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn only_role_managers_can_assign_a_role(app: Application) -> laravel::Result<()> {
    let actor = user_with(&[
        Permission::ViewUsers,
        Permission::CreateUsers,
        Permission::UpdateUsers,
    ])
    .await?;
    let admin = Role::factory().with_permissions(&Permission::ALL).create().await?;
    let target = User::factory().create().await?;
    let role_id = admin.id.to_string();

    app.post(route!(users::store)?)
        .acting_as(&actor)
        .form([
            ("name", "Taylor"),
            ("email", "taylor@example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
            ("role_id", role_id.as_str()),
        ])
        .await
        .assert_redirect();
    app.put(route!(users::update, &target)?)
        .acting_as(&actor)
        .form([
            ("name", "Changed"),
            ("email", target.email.as_str()),
            ("role_id", role_id.as_str()),
        ])
        .await
        .assert_redirect();

    app.assert_database_has("users", json!({ "email": "taylor@example.com" })).await;
    app.assert_database_has("users", json!({ "id": target.id, "name": "Changed" })).await;
    app.assert_database_missing("users", json!({ "role_id": admin.id })).await;

    Ok(())
}

#[laravel::test]
async fn only_role_managers_can_change_role_managers(app: Application) -> laravel::Result<()> {
    let actor = user_with(&[Permission::UpdateUsers, Permission::DeleteUsers]).await?;
    let admin = user_with(&Permission::ALL).await?;

    app.put(route!(users::update, &admin)?)
        .acting_as(&actor)
        .form([("name", "Changed"), ("email", "changed@example.com")])
        .await
        .assert_forbidden();
    app.delete(route!(users::destroy, &admin)?)
        .acting_as(&actor)
        .await
        .assert_forbidden();

    app.assert_model_exists(&admin).await;

    Ok(())
}

#[laravel::test]
async fn users_cannot_change_their_own_role_or_delete_themselves(
    app: Application,
) -> laravel::Result<()> {
    let admin = user_with(&Permission::ALL).await?;

    app.put(route!(users::update, &admin)?)
        .acting_as(&admin)
        .form([("name", "Admin"), ("email", admin.email.as_str()), ("role_id", "")])
        .await
        .assert_redirect();
    app.delete(route!(users::destroy, &admin)?)
        .acting_as(&admin)
        .await
        .assert_forbidden();

    app.assert_database_has(
        "users",
        json!({ "id": admin.id, "name": "Admin", "role_id": admin.role_id }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn emails_must_be_unique(app: Application) -> laravel::Result<()> {
    let admin = user_with(&Permission::ALL).await?;
    let target = User::factory().create().await?;

    app.put(route!(users::update, &target)?)
        .acting_as(&admin)
        .form([("name", "Taylor"), ("email", admin.email.as_str())])
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn users_can_be_deleted(app: Application) -> laravel::Result<()> {
    let actor = user_with(&[Permission::ViewUsers, Permission::DeleteUsers]).await?;
    let target = User::factory().create().await?;

    app.delete(route!(users::destroy, &target)?)
        .acting_as(&actor)
        .await
        .assert_redirect_to(route!(users::index)?);

    app.assert_model_missing(&target).await;

    Ok(())
}
