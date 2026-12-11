//! Handlers for `/api/v1`, one module per resource. A later version reuses these where its
//! contract is unchanged and adds its own module only for what differs.

pub mod auth;
pub mod passwords;
pub mod verification;
pub mod version;
