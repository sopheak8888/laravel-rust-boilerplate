use app::http::handlers::{roles, sessions};
use app::models::{Permission, Role, User};
use laravel::model::create;
use laravel::testing::prelude::*;

async fn user_with(permissions: &[Permission]) -> laravel::Result<User> {
    let role = Role::factory().with_permissions(permissions).create().await?;

    create!(User::factory() { role_id: role.id }).await
}

#[laravel::test]
async fn guests_must_log_in(app: Application) -> laravel::Result<()> {
    app.get(route!(roles::index)?)
        .await
        .assert_redirect_to(route!(sessions::create)?);

    Ok(())
}

#[laravel::test]
async fn only_role_managers_can_manage_roles(app: Application) -> laravel::Result<()> {
    let actor = user_with(&[Permission::ViewUsers, Permission::UpdateUsers]).await?;
    let role = Role::factory().create().await?;

    app.get(route!(roles::index)?).acting_as(&actor).await.assert_forbidden();
    app.get(route!(roles::create)?).acting_as(&actor).await.assert_forbidden();
    app.get(route!(roles::edit, &role)?).acting_as(&actor).await.assert_forbidden();
    app.post(route!(roles::store)?)
        .acting_as(&actor)
        .form([("name", "Editor")])
        .await
        .assert_forbidden();
    app.put(route!(roles::update, &role)?)
        .acting_as(&actor)
        .form([("name", "Editor")])
        .await
        .assert_forbidden();
    app.delete(route!(roles::destroy, &role)?)
        .acting_as(&actor)
        .await
        .assert_forbidden();

    app.assert_model_exists(&role).await;

    Ok(())
}

#[laravel::test]
async fn roles_can_be_created_and_updated(app: Application) -> laravel::Result<()> {
    let admin = user_with(&[Permission::ManageRoles]).await?;

    app.post(route!(roles::store)?)
        .acting_as(&admin)
        .form([("name", "Editor"), ("permissions[]", "users.view")])
        .await
        .assert_redirect_to(route!(roles::index)?);

    let role = Role::query().filter(Role::name.eq("Editor")).first_or_fail().await?;
    assert_eq!(role.permissions.0, [Permission::ViewUsers]);

    app.put(route!(roles::update, &role)?)
        .acting_as(&admin)
        .form([("name", "Editor")])
        .await
        .assert_redirect_to(route!(roles::index)?);

    assert!(Role::find_or_fail(role.id).await?.permissions.0.is_empty());

    Ok(())
}

#[laravel::test]
async fn unknown_permissions_and_duplicate_names_are_invalid(
    app: Application,
) -> laravel::Result<()> {
    let admin = user_with(&[Permission::ManageRoles]).await?;
    let role = Role::factory().create().await?;

    app.post(route!(roles::store)?)
        .acting_as(&admin)
        .form([("name", "Editor"), ("permissions[]", "everything")])
        .await
        .assert_invalid(&["permissions.0"]);
    app.post(route!(roles::store)?)
        .acting_as(&admin)
        .form([("name", role.name.as_str())])
        .await
        .assert_invalid(&["name"]);

    Ok(())
}

#[laravel::test]
async fn role_managers_keep_role_management_on_their_own_role(
    app: Application,
) -> laravel::Result<()> {
    let admin = user_with(&Permission::ALL).await?;
    let role = Role::find_or_fail(admin.role_id.unwrap()).await?;

    app.put(route!(roles::update, &role)?)
        .acting_as(&admin)
        .form([("name", "Administrator"), ("permissions[]", "users.view")])
        .await
        .assert_invalid(&["permissions"]);

    assert!(admin.has_permission(Permission::ManageRoles).await?);

    Ok(())
}

#[laravel::test]
async fn only_unused_roles_can_be_deleted(app: Application) -> laravel::Result<()> {
    let admin = user_with(&[Permission::ManageRoles]).await?;
    let own_role = Role::find_or_fail(admin.role_id.unwrap()).await?;
    let unused = Role::factory().create().await?;

    app.delete(route!(roles::destroy, &own_role)?)
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.delete(route!(roles::destroy, &unused)?)
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.assert_model_exists(&own_role).await;
    app.assert_model_missing(&unused).await;

    Ok(())
}
