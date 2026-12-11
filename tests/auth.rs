use app::models::{PersonalAccessToken, User};
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn registers_a_new_user_and_returns_a_token(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    let response = app
        .post("/api/v1/register")
        .json(json!({
            "name": "Ada Lovelace",
            "email": "Ada@Example.com",
            "password": "password123",
            "password_confirmation": "password123",
        }))
        .await;

    response
        .assert_created()
        .assert_json_path("success", true)
        .assert_json_path("data.user.email", "ada@example.com")
        .assert_json_missing_path("data.user.password");

    let token = response.json()["data"]["token"].as_str().unwrap_or_default().to_owned();
    app.get("/api/v1/me").token(&token).await.assert_ok();

    assert_eq!(mail.queued::<VerificationEmail>().len(), 1);

    Ok(())
}

#[laravel::test]
async fn registration_rejects_invalid_data(app: Application) {
    app.post("/api/v1/register")
        .json(json!({ "name": "", "email": "not-an-email", "password": "short", "password_confirmation": "other" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["name", "email", "password"]);
}

#[laravel::test]
async fn registration_rejects_a_duplicate_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/v1/register")
        .json(json!({
            "name": "Copy",
            "email": user.email,
            "password": "password123",
            "password_confirmation": "password123",
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn logs_in_with_valid_credentials(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let response = app
        .post("/api/v1/login")
        .json(json!({ "email": user.email, "password": "password" }))
        .await;

    response.assert_ok().assert_json_path("data.user.id", user.id);
    let token = response.json()["data"]["token"].as_str().unwrap_or_default().to_owned();
    app.get("/api/v1/me").token(&token).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn login_fails_with_a_wrong_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/v1/login")
        .json(json!({ "email": user.email, "password": "wrong-password" }))
        .await
        .assert_unauthorized()
        .assert_json_path("success", false)
        .assert_json_path("message", "Invalid credentials");

    Ok(())
}

#[laravel::test]
async fn login_fails_for_an_unknown_email(app: Application) {
    app.post("/api/v1/login")
        .json(json!({ "email": "nobody@example.com", "password": "password" }))
        .await
        .assert_unauthorized();
}

#[laravel::test]
async fn login_is_rate_limited(app: Application) {
    for _ in 0..5 {
        app.post("/api/v1/login")
            .json(json!({ "email": "nobody@example.com", "password": "password" }))
            .await
            .assert_unauthorized();
    }

    app.post("/api/v1/login")
        .json(json!({ "email": "nobody@example.com", "password": "password" }))
        .await
        .assert_too_many_requests();
}

#[laravel::test]
async fn logout_revokes_only_the_current_token(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let current = PersonalAccessToken::issue(&user, "phone").await?;
    let other = PersonalAccessToken::issue(&user, "laptop").await?;

    app.post("/api/v1/logout").token(&current).await.assert_ok();

    app.get("/api/v1/me").token(&current).await.assert_unauthorized();
    app.get("/api/v1/me").token(&other).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn protected_routes_require_a_valid_token(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = PersonalAccessToken::issue(&user, "test").await?;
    let (id, _) = token.split_once('|').unwrap_or_default();

    app.post("/api/v1/logout").await.assert_unauthorized();
    app.get("/api/v1/me").await.assert_unauthorized();
    app.get("/api/v1/me").token("garbage").await.assert_unauthorized();
    app.get("/api/v1/me")
        .token(format!("{id}|wrong-secret"))
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn me_returns_the_user_without_secrets(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = PersonalAccessToken::issue(&user, "test").await?;

    app.get("/api/v1/me")
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("data.id", user.id)
        .assert_json_path("data.email", user.email.as_str())
        .assert_json_missing_path("data.password")
        .assert_json_missing_path("data.remember_token");

    Ok(())
}

#[laravel::test]
async fn tokens_never_expire_when_no_expiration_is_configured(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = PersonalAccessToken::issue(&user, "test").await?;

    app.travel(3650.days());
    app.get("/api/v1/me").token(&token).await.assert_ok();

    Ok(())
}

fn app_with_token_expiration() -> Application {
    app::testing::configure()
        .with_envs([("TOKEN_EXPIRATION", "60")])
        .create()
}

#[laravel::test(app = app_with_token_expiration)]
async fn tokens_expire_after_the_configured_minutes(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = PersonalAccessToken::issue(&user, "test").await?;

    app.travel(59.minutes());
    app.get("/api/v1/me").token(&token).await.assert_ok();

    app.travel(2.minutes());
    app.get("/api/v1/me").token(&token).await.assert_unauthorized();

    Ok(())
}
