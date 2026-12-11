use laravel::testing::prelude::*;
use utoipa::OpenApi;

// Not `app::testing`: its `refresh_database` (rightly) refuses to run outside APP_ENV=testing.
fn app_in(env: &'static str) -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", env),
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "memory"),
            ("QUEUE_CONNECTION", "sync"),
            ("OTEL_SDK_DISABLED", "true"),
        ])
        .create()
}

#[laravel::test]
async fn docs_are_served_locally() {
    let app = app_in("local");
    app.get("/api/openapi.json").await.assert_ok();
    app.get("/api/docs").await.assert_ok();
}

#[laravel::test]
async fn docs_are_hidden_in_production() {
    let app = app_in("production");
    app.get("/api/openapi.json").await.assert_not_found();
    app.get("/api/docs").await.assert_not_found();
}

#[test]
fn spec_documents_the_version_route() {
    let spec = app::openapi::ApiDoc::openapi();
    assert!(spec.paths.paths.contains_key("/api/v1/version"));
}

// Swagger UI shows "Could not resolve reference" for any $ref whose schema isn't in components.
#[test]
fn every_schema_reference_resolves() {
    let spec = serde_json::to_value(app::openapi::ApiDoc::openapi()).unwrap_or_default();
    let schemas = &spec["components"]["schemas"];

    let mut stack = vec![&spec];
    while let Some(value) = stack.pop() {
        match value {
            serde_json::Value::Object(map) => {
                if let Some(serde_json::Value::String(target)) = map.get("$ref") {
                    let name = target.trim_start_matches("#/components/schemas/");
                    assert!(schemas.get(name).is_some(), "unresolved schema reference: {target}");
                }
                stack.extend(map.values());
            }
            serde_json::Value::Array(items) => stack.extend(items),
            _ => {}
        }
    }
}
