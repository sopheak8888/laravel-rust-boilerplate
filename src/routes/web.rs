use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::head::Head;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{dashboard, registrations, roles, sessions, users, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route
            .get("/login", sessions::create)
            .with_head(Head::new().title("Log in"));
        route.post("/login", sessions::store);

        route
            .get("/register", registrations::create)
            .with_head(Head::new().title("Register"));
        route.post("/register", registrations::store);
    });

    route.middleware(Authenticate).group(|route| {
        route
            .get("/dashboard", dashboard::show)
            .with_head(Head::new().title("Dashboard"));
        route.post("/logout", sessions::destroy);

        resource!(users);
        resource!(roles);
    });

    route.fallback(async || laravel::abort(404));
}
