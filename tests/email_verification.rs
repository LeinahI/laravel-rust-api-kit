use app::models::{PersonalAccessToken, User};
use laravel::auth::{MustVerifyEmail, VerificationEmail};
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn verifies_the_email_with_the_signed_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;
    let token = PersonalAccessToken::issue(&user, "test").await?;

    app.post("/api/v1/email/resend").token(&token).await.assert_ok();

    let emails = mail.queued::<VerificationEmail>();
    let link = emails[0].mailable().url.clone();

    app.post(&link)
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("message", "Email verified successfully");

    let user = User::find(user.id).await?.unwrap_or(user);
    assert!(user.has_verified_email());

    Ok(())
}

#[laravel::test]
async fn the_link_sent_on_registration_verifies_the_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    let response = app
        .post("/api/v1/register")
        .json(serde_json::json!({
            "name": "Jane",
            "email": "jane@example.com",
            "password": "Str0ng!Passw0rd#2026",
            "password_confirmation": "Str0ng!Passw0rd#2026",
        }))
        .await;
    response.assert_created();
    let token = response.json()["data"]["token"].as_str().unwrap_or_default().to_owned();
    let link = mail.queued::<VerificationEmail>()[0].mailable().url.clone();

    app.post(&link)
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("message", "Email verified successfully");

    Ok(())
}

#[laravel::test]
async fn reports_an_already_verified_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;
    let token = PersonalAccessToken::issue(&user, "test").await?;

    app.post("/api/v1/email/resend").token(&token).await.assert_ok();
    let link = mail.queued::<VerificationEmail>()[0].mailable().url.clone();

    app.post(&link).token(&token).await.assert_ok();
    app.post(&link)
        .token(&token)
        .await
        .assert_ok()
        .assert_json_path("message", "Email already verified");

    Ok(())
}

#[laravel::test]
async fn verification_requires_authentication(app: Application) {
    app.post("/api/v1/email/verify/1/hash").await.assert_unauthorized();
    app.post("/api/v1/email/resend").await.assert_unauthorized();
}

#[laravel::test]
async fn verification_rejects_a_tampered_link(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;
    let token = PersonalAccessToken::issue(&user, "test").await?;

    app.post(format!(
        "/api/v1/email/verify/{}/forged?expires=9999999999&signature=forged",
        user.id
    ))
    .token(&token)
    .await
    .assert_forbidden();

    Ok(())
}

#[laravel::test]
async fn resend_refuses_an_already_verified_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let token = PersonalAccessToken::issue(&user, "test").await?;

    app.post("/api/v1/email/resend")
        .token(&token)
        .await
        .assert_bad_request()
        .assert_json_path("message", "Email already verified");

    assert!(mail.queued::<VerificationEmail>().is_empty());

    Ok(())
}

#[laravel::test]
async fn resend_is_rate_limited(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();
    let user = User::factory().unverified().create().await?;
    let token = PersonalAccessToken::issue(&user, "test").await?;

    for _ in 0..6 {
        app.post("/api/v1/email/resend").token(&token).await.assert_ok();
    }

    app.post("/api/v1/email/resend")
        .token(&token)
        .await
        .assert_too_many_requests();

    Ok(())
}
