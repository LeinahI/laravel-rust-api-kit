use laravel::auth::Authenticated;
use laravel::hash::{self, Password};
use laravel::http::{Created, StatusCode};
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use utoipa::ToSchema;

use crate::http::responses::{self, ApiResponse, MessageResponse};
use crate::models::{PersonalAccessToken, User};

const TOKEN_NAME: &str = "auth-token";

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
}

/// The API kit's `UserResource`: the fields a client may see.
#[derive(Serialize, ToSchema)]
pub struct UserResource {
    pub id: u64,
    pub name: String,
    pub email: String,
    #[schema(value_type = Option<String>, format = DateTime)]
    pub email_verified_at: Option<Timestamp>,
    #[schema(value_type = String, format = DateTime)]
    pub created_at: Timestamp,
    #[schema(value_type = String, format = DateTime)]
    pub updated_at: Timestamp,
}

impl From<User> for UserResource {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            name: user.name,
            email: user.email,
            email_verified_at: user.email_verified_at,
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}

#[derive(Serialize, ToSchema)]
pub struct AuthPayload {
    pub user: UserResource,
    /// Send as `Authorization: Bearer {token}`. Shown only once.
    pub token: String,
}

#[utoipa::path(post, path = "/api/v1/register", tag = "auth",
    request_body(content = inline(RegisterBody)),
    responses(
        (status = 201, body = ApiResponse<AuthPayload>),
        (status = 422, description = "Validation failed"),
        (status = 429, description = "Too many attempts"),
    ))]
pub async fn register(Valid(form): Valid<Register>) -> laravel::Result<Created<ApiResponse<AuthPayload>>> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    super::verification::send_link(&user).await?;

    let token = PersonalAccessToken::issue(&user, TOKEN_NAME).await?;

    Ok(responses::created(
        AuthPayload {
            user: user.into(),
            token,
        },
        "User registered successfully. Please check your email to verify your account.",
    ))
}

#[utoipa::path(post, path = "/api/v1/login", tag = "auth",
    request_body(content = inline(LoginBody)),
    responses(
        (status = 200, body = ApiResponse<AuthPayload>),
        (status = 401, body = MessageResponse, description = "Invalid credentials"),
        (status = 429, description = "Too many attempts"),
    ))]
pub async fn login(Valid(form): Valid<Login>) -> laravel::Result<Response> {
    let user = User::first_where(User::email.eq(&form.email)).await?;

    let Some(user) = user else {
        return Ok(responses::error(StatusCode::UNAUTHORIZED, "Invalid credentials"));
    };
    if !hash::check(&form.password, &user.password).await {
        return Ok(responses::error(StatusCode::UNAUTHORIZED, "Invalid credentials"));
    }

    let token = PersonalAccessToken::issue(&user, TOKEN_NAME).await?;

    Ok(responses::success(
        AuthPayload {
            user: user.into(),
            token,
        },
        "Login successful",
    )
    .into_response())
}

#[utoipa::path(post, path = "/api/v1/logout", tag = "auth", security(("bearer" = [])),
    responses((status = 200, body = MessageResponse), (status = 401, description = "Unauthenticated")))]
pub async fn logout(_: Authenticated<User>, request: Request) -> laravel::Result<Json<MessageResponse>> {
    let current = match request.bearer_token() {
        Some(plain) => PersonalAccessToken::find_by_plain_text(plain).await?,
        None => None,
    };

    if let Some(token) = current {
        token.delete().await?;
    }

    Ok(responses::message("Logged out successfully"))
}

#[utoipa::path(get, path = "/api/v1/me", tag = "auth", security(("bearer" = [])),
    responses((status = 200, body = ApiResponse<UserResource>), (status = 401, description = "Unauthenticated")))]
pub async fn me(Authenticated(user): Authenticated<User>) -> Json<ApiResponse<UserResource>> {
    responses::success(user.into(), "Success")
}

// Request body shapes for the OpenAPI document only; the handlers validate `Register` and `Login`...
#[derive(ToSchema)]
#[allow(dead_code)]
struct RegisterBody {
    name: String,
    email: String,
    password: String,
    password_confirmation: String,
}

#[derive(ToSchema)]
#[allow(dead_code)]
struct LoginBody {
    email: String,
    password: String,
}
