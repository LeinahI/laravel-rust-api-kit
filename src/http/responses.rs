use laravel::http::{Created, StatusCode};
use laravel::prelude::*;
use serde::Serialize;
use utoipa::ToSchema;

/// The JSON envelope every endpoint returns: `{ success, message, data }`, like the API kit's `ApiResponse` trait.
#[derive(Serialize, ToSchema)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub message: String,
    pub data: Option<T>,
}

/// A message-only response, for endpoints that return no data. Its own type rather than
/// `ApiResponse<()>`: utoipa documents `()` as a `TupleUnit` schema it never registers.
#[derive(Serialize, ToSchema)]
pub struct MessageResponse {
    pub success: bool,
    pub message: String,
    /// Always `null`.
    #[schema(value_type = Option<Object>)]
    pub data: Option<()>,
}

pub fn success<T: Serialize>(data: T, message: &str) -> Json<ApiResponse<T>> {
    Json(ApiResponse {
        success: true,
        message: message.to_owned(),
        data: Some(data),
    })
}

pub fn created<T: Serialize>(data: T, message: &str) -> Created<ApiResponse<T>> {
    Created(ApiResponse {
        success: true,
        message: message.to_owned(),
        data: Some(data),
    })
}

pub fn message(message: &str) -> Json<MessageResponse> {
    Json(MessageResponse {
        success: true,
        message: message.to_owned(),
        data: None,
    })
}

pub fn error(status: StatusCode, message: &str) -> Response {
    let body = MessageResponse {
        success: false,
        message: message.to_owned(),
        data: None,
    };

    (status, Json(body)).into_response()
}
