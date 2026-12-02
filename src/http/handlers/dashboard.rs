use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Role, RolePolicy, User, UserPolicy};

#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let recent_users = if user.can(UserPolicy::view_any, ()).await? {
        let users = User::query()
            .with(User::role)
            .order_by(User::id.desc())
            .limit(5)
            .get()
            .await?;

        Some(users)
    } else {
        None
    };

    let roles = if user.can(RolePolicy::manage, ()).await? {
        let roles = Role::query()
            .with_count(Role::users)
            .order_by(Role::name.asc())
            .get()
            .await?;

        Some(roles)
    } else {
        None
    };

    Ok(inertia::render(
        "Dashboard",
        props! { recentUsers => recent_users, roles },
    ))
}
