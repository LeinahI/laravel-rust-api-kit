use laravel::config::Section;
use laravel::time::ExactDuration;

/// API token settings: the equivalent of Sanctum's `config/sanctum.php`.
#[derive(Debug, Clone, Section)]
pub struct Tokens {
    /// Minutes until an issued token expires. Unset means tokens never expire, like Sanctum's
    /// `'expiration' => null`.
    #[env("TOKEN_EXPIRATION", minutes)]
    pub expiration: Option<ExactDuration>,
}
