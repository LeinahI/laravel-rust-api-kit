use laravel::auth::{Authenticated, EmailVerification, MustVerifyEmail, VerificationEmail};
use laravel::http::StatusCode;
use laravel::prelude::*;
use laravel::{mail, url};
use sha1::{Digest, Sha1};

use crate::http::responses::{self, MessageResponse};
use crate::models::User;

/// Opens the signed link from the verification email. The client forwards the link's path and query
/// here with the user's bearer token.
#[laravel::auth::page(verify_email)]
#[utoipa::path(post, path = "/api/v1/email/verify/{id}/{hash}", tag = "verification", security(("bearer" = [])),
    params(
        ("id" = u64, Path, description = "User ID from the link"),
        ("hash" = String, Path, description = "Email hash from the link"),
        ("expires" = u64, Query, description = "From the signed link"),
        ("signature" = String, Query, description = "From the signed link"),
    ),
    responses(
        (status = 200, body = MessageResponse),
        (status = 403, description = "Expired, tampered, or another user's link"),
    ))]
pub async fn verify(
    Authenticated(user): Authenticated<User>,
    verification: EmailVerification<User>,
) -> laravel::Result<Json<MessageResponse>> {
    if user.has_verified_email() {
        return Ok(responses::message("Email already verified"));
    }

    verification.verify().await?;

    Ok(responses::message("Email verified successfully"))
}

#[utoipa::path(post, path = "/api/v1/email/resend", tag = "verification", security(("bearer" = [])),
    responses(
        (status = 200, body = MessageResponse),
        (status = 400, body = MessageResponse, description = "Email already verified"),
    ))]
pub async fn resend(
    Authenticated(user): Authenticated<User>,
    verification: EmailVerification<User>,
) -> laravel::Result<Response> {
    if user.has_verified_email() {
        return Ok(responses::error(StatusCode::BAD_REQUEST, "Email already verified"));
    }

    verification.send_link(&user).await?;

    Ok(responses::message("Verification email sent successfully").into_response())
}

/// Emails a verification link from a guest route (register), where `EmailVerification` can't be
/// extracted: it needs a guard or a session. Signs the same link the framework's `send_link` does.
pub async fn send_link(user: &User) -> laravel::Result<()> {
    let hash = hex::encode(Sha1::digest(user.email.as_bytes()));
    let url = url::temporary_signed_route(verify, 60.minutes(), [("id", user.id.to_string()), ("hash", hash)])?;

    mail::to(user).queue(VerificationEmail { url }).await
}
