use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;

use crate::models::{PersonalAccessToken, User};

/// Authenticates API requests by their `Authorization: Bearer {id}|{secret}` token (the `auth:sanctum` guard).
#[singleton]
pub struct ApiTokens;

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(plain) = request.bearer_token() else {
            return Ok(None);
        };
        let Some(mut token) = PersonalAccessToken::find_by_plain_text(plain).await? else {
            return Ok(None);
        };
        let Some(user) = token.user().await? else {
            return Ok(None);
        };

        token.mark_used().await?;

        Ok(Some(user))
    }
}
