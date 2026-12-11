use app::models::{PersonalAccessToken, User};
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::testing::prelude::*;

async fn request_reset_token(app: &Application, mail: &mail::MailFake, email: &str) -> String {
    app.post("/api/v1/forgot-password")
        .json(json!({ "email": email }))
        .await
        .assert_ok();

    mail.queued::<ResetPasswordEmail>()[0].mailable().token.clone()
}

#[laravel::test]
async fn sends_a_reset_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/api/v1/forgot-password")
        .json(json!({ "email": user.email }))
        .await
        .assert_ok()
        .assert_json_path("success", true);

    assert_eq!(mail.queued::<ResetPasswordEmail>().len(), 1);

    Ok(())
}

#[laravel::test]
async fn an_unknown_email_gets_the_same_answer_and_no_mail(app: Application) {
    let mail = mail::fake();

    app.post("/api/v1/forgot-password")
        .json(json!({ "email": "nobody@example.com" }))
        .await
        .assert_ok()
        .assert_json_path("success", true);

    assert!(mail.queued::<ResetPasswordEmail>().is_empty());
}

#[laravel::test]
async fn forgot_password_is_rate_limited(app: Application) {
    let _mail = mail::fake();

    for _ in 0..6 {
        app.post("/api/v1/forgot-password")
            .json(json!({ "email": "nobody@example.com" }))
            .await
            .assert_ok();
    }

    app.post("/api/v1/forgot-password")
        .json(json!({ "email": "nobody@example.com" }))
        .await
        .assert_too_many_requests();
}

#[laravel::test]
async fn resets_the_password_and_revokes_every_token(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let old_token = PersonalAccessToken::issue(&user, "test").await?;
    let reset_token = request_reset_token(&app, &mail, &user.email).await;

    app.post("/api/v1/reset-password")
        .json(json!({
            "token": reset_token,
            "email": user.email,
            "password": "new-password1",
            "password_confirmation": "new-password1",
        }))
        .await
        .assert_ok()
        .assert_json_path("message", "Password reset successfully");

    app.get("/api/v1/me").token(&old_token).await.assert_unauthorized();
    app.post("/api/v1/login")
        .json(json!({ "email": user.email, "password": "new-password1" }))
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn reset_fails_with_an_invalid_token(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/v1/reset-password")
        .json(json!({
            "token": "invalid",
            "email": user.email,
            "password": "new-password1",
            "password_confirmation": "new-password1",
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn reset_fails_with_mismatched_passwords(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let reset_token = request_reset_token(&app, &mail, &user.email).await;

    app.post("/api/v1/reset-password")
        .json(json!({
            "token": reset_token,
            "email": user.email,
            "password": "new-password1",
            "password_confirmation": "different1",
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["password"]);

    Ok(())
}
