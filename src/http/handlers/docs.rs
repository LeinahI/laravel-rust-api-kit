use laravel::axum::response::Html;
use laravel::prelude::*;
use utoipa::OpenApi;

use crate::openapi::ApiDoc;

pub async fn spec() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}

// Swagger UI loads from a CDN, so nothing is embedded in the binary.
pub async fn show() -> Html<&'static str> {
    Html(
        r##"<!doctype html>
<html>
<head>
  <meta charset="utf-8">
  <title>Laravel Rust API docs</title>
  <link rel="stylesheet" href="https://unpkg.com/swagger-ui-dist@5/swagger-ui.css">
</head>
<body>
  <div id="swagger-ui"></div>
  <script src="https://unpkg.com/swagger-ui-dist@5/swagger-ui-bundle.js"></script>
  <script>SwaggerUIBundle({ url: "/api/openapi.json", dom_id: "#swagger-ui" });</script>
</body>
</html>"##,
    )
}
