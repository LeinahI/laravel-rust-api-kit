use laravel::prelude::*;

use crate::http::handlers::docs;

pub mod v1;

// URI versioning like the API kit's routes/api/v1.php: each version mounts under its prefix.
// `local` is APP_ENV=local; docs routes aren't registered anywhere else, so they 404.
pub fn routes(route: &mut Router, local: bool) {
    route.prefix("v1").group(v1::routes);

    if local {
        route.get("/openapi.json", docs::spec);
        route.get("/docs", docs::show);
    }
}
