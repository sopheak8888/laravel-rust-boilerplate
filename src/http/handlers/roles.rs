use laravel::db::Json;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::models::{Permission, Role, RolePolicy, User};

#[laravel::input]
#[validate(authorize(RolePolicy::manage))]
pub struct NewRole {
    #[validate(required, max_length(255), unique(Role::name))]
    name: String,
    #[serde(default)]
    #[validate(distinct)]
    permissions: Vec<Permission>,
}

#[laravel::input]
#[validate(authorize(RolePolicy::manage))]
pub struct EditRole {
    #[validate(required, max_length(255), unique(Role::name, ignore = route("role")))]
    name: String,
    #[serde(default)]
    #[validate(distinct)]
    permissions: Vec<Permission>,
}

pub async fn index(actor: Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(RolePolicy::manage, ()).await?;

    let roles = Role::query()
        .with_count(Role::users)
        .order_by(Role::name.asc())
        .get()
        .await?;

    head::merge(Head::new().title("Roles"));

    Ok(inertia::render(
        "Roles/Index",
        props! { roles, permissions => permission_options() },
    ))
}

pub async fn create(actor: Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(RolePolicy::manage, ()).await?;

    head::merge(Head::new().title("Create role"));

    Ok(inertia::render(
        "Roles/Create",
        props! { permissions => permission_options() },
    ))
}

pub async fn store(Valid(form): Valid<NewRole>) -> laravel::Result<Redirect> {
    create!(Role {
        name: &form.name,
        permissions: Json(form.permissions),
    })
    .await?;

    inertia::flash("toast", "Role created.")?;

    Ok(redirect!(index))
}

pub async fn edit(actor: Authenticated<User>, role: Role) -> laravel::Result<Page> {
    actor.authorize(RolePolicy::manage, ()).await?;

    head::merge(Head::new().title("Edit role"));

    Ok(inertia::render(
        "Roles/Edit",
        props! { role, permissions => permission_options() },
    ))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    mut role: Role,
    Valid(form): Valid<EditRole>,
) -> laravel::Result<Redirect> {
    let own_role = actor.role_id == Some(role.id);

    if own_role && !form.permissions.contains(&Permission::ManageRoles) {
        invalid!(permissions => "You cannot remove role management from your own role.");
    }

    update!(role {
        name: &form.name,
        permissions: Json(form.permissions),
    })
    .await?;

    inertia::flash("toast", "Role updated.")?;

    Ok(redirect!(index))
}

pub async fn destroy(actor: Authenticated<User>, role: Role) -> laravel::Result<Redirect> {
    actor.authorize(RolePolicy::manage, ()).await?;

    if role.users().exists().await? {
        inertia::flash("toast", "Remove this role from its users before you delete it.")?;

        return Ok(redirect!(index));
    }

    role.delete().await?;

    inertia::flash("toast", "Role deleted.")?;

    Ok(redirect!(index))
}

fn permission_options() -> Vec<Value> {
    Permission::ALL
        .map(|permission| json!({ "value": permission, "label": permission.label() }))
        .to_vec()
}
