// ログイン・新規登録・試行制限・エラーページが壊れていないかを確かめるテスト。
// 動かし方: docker compose exec app cargo test
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn user() -> laravel::Result<User> {
    create!(User::factory() {
        name: "Taro",
        email: "taro@example.com",
    })
    .await
}

#[laravel::test]
async fn the_login_page_renders(app: Application) {
    app.get("/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/Login");
}

#[laravel::test]
async fn users_can_register_and_land_on_the_dashboard(app: Application) {
    app.post("/register")
        .form([
            ("name", "Taro"),
            ("email", "Taro@Example.com"),
            ("password", "password-123"),
            ("password_confirmation", "password-123"),
        ])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_authenticated()
        .assert_inertia()
        .component("Dashboard")
        .flash("toast", "登録しました。ようこそ!");

    app.assert_database_has("users", json!({ "email": "taro@example.com" }))
        .await;
}

#[laravel::test]
async fn registration_rejects_a_taken_email(app: Application) -> laravel::Result<()> {
    let user = user().await?;

    app.post("/register")
        .from("/register")
        .form([
            ("name", "Someone"),
            ("email", user.email.as_str()),
            ("password", "password-123"),
            ("password_confirmation", "password-123"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_log_in_and_out(app: Application) -> laravel::Result<()> {
    let user = user().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = user().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn login_locks_after_five_failures(app: Application) -> laravel::Result<()> {
    let user = user().await?;

    for _ in 0..5 {
        app.post("/login")
            .from("/login")
            .form([("email", user.email.as_str()), ("password", "wrong")])
            .await;
    }

    // 正しいパスワードでも、止まっている間は受け付けない
    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    app.travel(16.minutes());

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn email_variants_do_not_reach_the_same_account(app: Application) -> laravel::Result<()> {
    user().await?;

    for email in [
        "t\u{e0}ro@example.com",
        "taro@ex\u{e1}mple.com",
        "\u{ad}taro@example.com",
        "\u{ff54}aro@example.com",
    ] {
        app.post("/login")
            .from("/login")
            .form([("email", email), ("password", "password")])
            .await
            .assert_guest();
    }

    Ok(())
}

#[laravel::test]
async fn the_dashboard_is_for_logged_in_users_only(app: Application) -> laravel::Result<()> {
    app.get("/dashboard").await.assert_redirect_to("/login");

    let user = user().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .has("joinedAt");

    Ok(())
}

#[laravel::test]
async fn unknown_pages_show_the_error_page(app: Application) {
    app.get("/no-such-page")
        .await
        .assert_not_found()
        .assert_inertia()
        .component("Error");
}
