// デモページ(セットアップ完了)のテスト。
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_checks_the_setup(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Welcome")
        .equals("database.ok", true)
        .equals("tables.ok", true);
}

// ★refresh_database は本番の設定では動かない(表を消すため)。DBを使わないテストなので、付けずに組み立てる。
fn production() -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "production"),
            ("APP_DEBUG", "false"),
            ("APP_URL", "http://localhost"),
            ("APP_KEY", "base64:dGVzdC1rZXktdGVzdC1rZXktdGVzdC1rZXktMTIzNDU="),
        ])
        .create()
}

// 本番ではデモページを出さない(DBの版などを外に見せないため)
#[laravel::test(app = production)]
async fn the_welcome_page_is_hidden_in_production(app: Application) {
    app.get("/").await.assert_not_found();
}
