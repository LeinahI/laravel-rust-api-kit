use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::prelude::*;
use serde::Serialize;
use utoipa::ToSchema;

use crate::http::responses::{self, ApiResponse, MessageResponse};
use crate::models::{PersonalAccessToken, User};

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[derive(Serialize, ToSchema)]
pub struct ResetLinkData {
    pub token: String,
    pub email: String,
}

#[utoipa::path(post, path = "/api/v1/forgot-password", tag = "passwords",
    request_body(content = inline(ForgotPasswordBody)),
    responses((status = 200, body = MessageResponse), (status = 429, description = "Too many attempts")))]
pub async fn forgot(
    passwords: Passwords<User>,
    Valid(form): Valid<ForgotPassword>,
) -> laravel::Result<Json<MessageResponse>> {
    passwords.send_reset_link(&form.email).await?;

    // Same answer whether or not the account exists, so the endpoint can't be used to find emails...
    Ok(responses::message(
        "If that email has an account, we've sent it a password reset link.",
    ))
}

/// Where the reset email links to. Returns the token and email for the client's reset form.
#[laravel::auth::page(reset_password)]
#[utoipa::path(get, path = "/api/v1/reset-password/{token}", tag = "passwords",
    params(("token" = String, Path), ("email" = String, Query)),
    responses((status = 200, body = ApiResponse<ResetLinkData>)))]
pub async fn show(
    Params(token): Params<String>,
    Query(ResetLink { email }): Query<ResetLink>,
) -> Json<ApiResponse<ResetLinkData>> {
    responses::success(ResetLinkData { token, email }, "Success")
}

#[utoipa::path(post, path = "/api/v1/reset-password", tag = "passwords",
    request_body(content = inline(ResetPasswordBody)),
    responses(
        (status = 200, body = MessageResponse),
        (status = 422, description = "Invalid or expired reset token"),
    ))]
pub async fn reset(
    passwords: Passwords<User>,
    Valid(form): Valid<ResetPassword>,
) -> laravel::Result<Json<MessageResponse>> {
    let user = passwords.reset(&form.email, &form.token, &form.password).await?;

    PersonalAccessToken::revoke_all_for(&user).await?;

    Ok(responses::message("Password reset successfully"))
}

// Request body shapes for the OpenAPI document only...
#[derive(ToSchema)]
#[allow(dead_code)]
struct ForgotPasswordBody {
    email: String,
}

#[derive(ToSchema)]
#[allow(dead_code)]
struct ResetPasswordBody {
    token: String,
    email: String,
    password: String,
    password_confirmation: String,
}
