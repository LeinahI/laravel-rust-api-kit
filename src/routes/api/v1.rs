use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::guards::ApiTokens;
use crate::http::handlers::api::v1::{auth, passwords, verification, version};

pub fn routes(route: &mut Router) {
    route.get("/version", version::show);

    // The API kit's `throttle:auth`: 5 a minute per IP against brute force...
    route.middleware(Throttle::per_minute(5).bucket("auth")).group(|route| {
        route.post("/register", auth::register);
        route.post("/login", auth::login);
    });

    route
        .middleware(Throttle::per_minute(6).bucket("passwords"))
        .group(|route| {
            route.post("/forgot-password", passwords::forgot);
            route.post("/reset-password", passwords::reset);
        });
    route.get("/reset-password/{token}", passwords::show);

    // Throttle comes after the guard so it counts per user rather than per IP...
    route
        .middleware(Authenticate::via::<ApiTokens>())
        .middleware(Throttle::per_minute(120).bucket("authenticated"))
        .group(|route| {
            route.post("/logout", auth::logout);
            route.get("/me", auth::me);

            route
                .post("/email/verify/{id}/{hash}", verification::verify)
                .middleware(Throttle::per_minute(6).bucket("verification-verify"));
            route
                .post("/email/resend", verification::resend)
                .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        });
}
