use app::http::handlers::{dashboard, registrations};
use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_register_page_renders(app: Application) -> laravel::Result<()> {
    app.get(route!(registrations::create)?)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Register");

    Ok(())
}

#[laravel::test]
async fn guests_can_register(app: Application) -> laravel::Result<()> {
    app.post(route!(registrations::store)?)
        .form([
            ("name", "Taylor"),
            ("email", "Taylor@Example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated();

    app.assert_database_has(
        "users",
        json!({ "name": "Taylor", "email": "taylor@example.com" }),
    )
    .await;
    app.assert_database_missing("users", json!({ "password": "correct-horse-battery" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn emails_must_be_unique(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post(route!(registrations::store)?)
        .form([
            ("name", "Taylor"),
            ("email", user.email.to_uppercase().as_str()),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn passwords_must_be_confirmed(app: Application) -> laravel::Result<()> {
    app.post(route!(registrations::store)?)
        .form([
            ("name", "Taylor"),
            ("email", "taylor@example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "different"),
        ])
        .await
        .assert_invalid(&["password"])
        .assert_guest();

    app.assert_database_count("users", 0).await;

    Ok(())
}

#[laravel::test]
async fn logged_in_users_skip_the_register_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get(route!(registrations::create)?)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(dashboard::show)?);

    Ok(())
}
