use laravel::model::{create, model, update};
use laravel::prelude::*;
use laravel::str;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

use crate::config::auth::Tokens;
use crate::models::User;

const USER_TOKENABLE: &str = "user";

/// A bearer token for API clients, stored as a SHA-256 hash like Sanctum's `personal_access_tokens`.
#[model]
pub struct PersonalAccessToken {
    pub id: u64,
    pub tokenable_type: String,
    pub tokenable_id: u64,
    pub name: String,
    #[serde(skip)]
    pub token: String,
    pub abilities: Option<String>,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// When a token issued now expires, from `TOKEN_EXPIRATION`; `None` keeps it valid until revoked.
fn expires_at() -> laravel::Result<Option<Timestamp>> {
    let Some(lifetime) = laravel::config().section::<Tokens>().expiration else {
        return Ok(None);
    };

    Ok(Some(laravel::now().checked_add(lifetime)?.timestamp()))
}

impl PersonalAccessToken {
    /// Issues a token for `user` and returns its plain text, `"{id}|{secret}"`, which is shown only once.
    pub async fn issue(user: &User, name: &str) -> laravel::Result<String> {
        let secret = str::random(40);

        let token = create!(PersonalAccessToken {
            tokenable_type: USER_TOKENABLE,
            tokenable_id: user.id,
            name,
            token: hash(&secret),
            expires_at: expires_at()?,
        })
        .await?;

        Ok(format!("{}|{secret}", token.id))
    }

    /// Finds the live token a client sent, or `None` if it is malformed, unknown, or expired.
    pub async fn find_by_plain_text(plain: &str) -> laravel::Result<Option<Self>> {
        let Some((id, secret)) = plain.split_once('|') else {
            return Ok(None);
        };
        let Ok(id) = id.parse::<u64>() else {
            return Ok(None);
        };
        let Some(token) = Self::find(id).await? else {
            return Ok(None);
        };

        // Both sides are SHA-256 digests, so a timing difference reveals nothing about the secret...
        if token.token != hash(secret) || token.is_expired() {
            return Ok(None);
        }

        Ok(Some(token))
    }

    pub async fn user(&self) -> laravel::Result<Option<User>> {
        if self.tokenable_type != USER_TOKENABLE {
            return Ok(None);
        }

        User::find(self.tokenable_id).await
    }

    pub async fn mark_used(&mut self) -> laravel::Result<()> {
        update!(self {
            last_used_at: laravel::now()
        })
        .await?;

        Ok(())
    }

    pub async fn revoke_all_for(user: &User) -> laravel::Result<u64> {
        Self::query()
            .filter(Self::tokenable_type.eq(USER_TOKENABLE) & Self::tokenable_id.eq(user.id))
            .delete()
            .await
    }

    fn is_expired(&self) -> bool {
        self.expires_at.as_ref().is_some_and(|at| at.is_past())
    }
}

fn hash(secret: &str) -> String {
    hex::encode(Sha256::digest(secret))
}

#[cfg(test)]
mod tests {
    use super::hash;

    #[test]
    fn hash_is_a_64_char_hex_digest_matching_the_column() {
        let digest = hash("secret");

        assert_eq!(digest.len(), 64);
        assert!(digest.chars().all(|c| c.is_ascii_hexdigit()));
        assert_eq!(digest, hash("secret"));
        assert_ne!(digest, hash("Secret"));
    }
}
