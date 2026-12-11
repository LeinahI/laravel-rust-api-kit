use laravel::prelude::*;
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Serialize, ToSchema)]
pub struct VersionResponse {
    /// The laravel-rust framework version.
    pub laravel: &'static str,
}

#[utoipa::path(get, path = "/api/v1/version", tag = "meta",
    responses((status = 200, description = "Framework version", body = VersionResponse)))]
pub async fn show() -> Json<VersionResponse> {
    Json(VersionResponse {
        laravel: laravel::VERSION,
    })
}
