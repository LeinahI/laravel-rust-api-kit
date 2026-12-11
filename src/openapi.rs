use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi};

use crate::http::handlers::api::v1::{auth, passwords, verification, version};

/// The OpenAPI document. Register every new handler in `paths(...)`.
#[derive(OpenApi)]
#[openapi(
    info(title = "Laravel Rust API"),
    modifiers(&BearerToken),
    paths(
        version::show,
        auth::register,
        auth::login,
        auth::logout,
        auth::me,
        verification::verify,
        verification::resend,
        passwords::forgot,
        passwords::show,
        passwords::reset,
    )
)]
pub struct ApiDoc;

struct BearerToken;

impl Modify for BearerToken {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            "bearer",
            SecurityScheme::Http(HttpBuilder::new().scheme(HttpAuthScheme::Bearer).build()),
        );
    }
}
