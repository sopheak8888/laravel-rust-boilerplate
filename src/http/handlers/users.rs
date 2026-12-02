use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Role, RolePolicy, User, UserPolicy};

#[laravel::input]
#[validate(authorize(UserPolicy::create))]
pub struct NewUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
    #[validate(exists(Role::id))]
    role_id: Option<i64>,
}

#[laravel::input]
#[validate(authorize(UserPolicy::update, route("user")))]
pub struct EditUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = route("user")))]
    email: String,
    #[validate(exists(Role::id))]
    role_id: Option<i64>,
}

pub async fn index(actor: Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::view_any, ()).await?;

    let users = User::query()
        .with(User::role)
        .order_by(User::id.desc())
        .paginate(15)
        .await?;

    head::merge(Head::new().title("Users"));

    Ok(inertia::render("Users/Index", props! { users }))
}

pub async fn create(actor: Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::create, ()).await?;

    let roles = assignable_roles(&actor, None).await?;

    head::merge(Head::new().title("Register user"));

    Ok(inertia::render("Users/Create", props! { roles }))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<NewUser>,
) -> laravel::Result<Redirect> {
    let role_id = if may_assign_role(&actor, None).await? {
        form.role_id
    } else {
        None
    };

    create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
        role_id,
    })
    .await?;

    inertia::flash("toast", "User registered.")?;

    Ok(redirect_after_change(&actor).await?)
}

pub async fn edit(actor: Authenticated<User>, user: User) -> laravel::Result<Page> {
    actor.authorize(UserPolicy::update, &user).await?;

    let roles = assignable_roles(&actor, Some(&user)).await?;

    head::merge(Head::new().title("Edit user"));

    Ok(inertia::render("Users/Edit", props! { user, roles }))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    mut user: User,
    Valid(form): Valid<EditUser>,
) -> laravel::Result<Redirect> {
    let role_id = if may_assign_role(&actor, Some(&user)).await? {
        form.role_id
    } else {
        user.role_id
    };

    update!(user {
        name: &form.name,
        email: &form.email,
        role_id,
    })
    .await?;

    inertia::flash("toast", "User updated.")?;

    Ok(redirect_after_change(&actor).await?)
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    user: User,
) -> laravel::Result<Redirect> {
    actor.authorize(UserPolicy::delete, &user).await?;

    user.delete().await?;

    inertia::flash("toast", "User deleted.")?;

    Ok(redirect_after_change(&actor).await?)
}

/// Nobody may change their own role, so the last role manager can't lock everyone out...
async fn may_assign_role(actor: &User, target: Option<&User>) -> laravel::Result<bool> {
    if target.is_some_and(|target| target.id == actor.id) {
        return Ok(false);
    }

    actor.can(RolePolicy::manage, ()).await
}

async fn assignable_roles(
    actor: &User,
    target: Option<&User>,
) -> laravel::Result<Option<Vec<Role>>> {
    if !may_assign_role(actor, target).await? {
        return Ok(None);
    }

    Ok(Some(Role::query().order_by(Role::name.asc()).get().await?))
}

async fn redirect_after_change(actor: &User) -> laravel::Result<Redirect> {
    if actor.can(UserPolicy::view_any, ()).await? {
        return Ok(redirect!(index));
    }

    Ok(redirect!(crate::http::handlers::dashboard::show))
}
