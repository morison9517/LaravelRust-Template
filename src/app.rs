// アプリの配線:認証・ルーティング・ミドルウェア・マイグレーション。
// リスナー・定期実行・コマンドは属性(#[listener] など)から自動で見つかるので、ここには書かない。
// 全員に影響するファイルなので、チームで作っているときは変更を先に共有する。

use laravel::config::{Config, Env};
use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, content_security_policy, example_middleware};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

/// .env.example に載せている見本の鍵。本番でこれが使われていたら起動を止める。
const EXAMPLE_APP_KEY: &str = "base64:ZnJhbWUtbGFyYXZlbC1ycy1leGFtcGxlLWtleS0wMDE=";

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_config(refuse_example_key_in_production)
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            // TRUSTED_PROXIES = Nginx のアドレス範囲。ここから来たヘッダーだけを信用する(空なら誰も信用しない)。
            // これが無いと、本番で全員のIPが Nginx のものに見え、HTTPSかどうかも分からなくなる。
            let proxies = trusted_proxies();
            if !proxies.is_empty() {
                middleware.trust_proxies(proxies);
            }

            // 合言葉(nonce)の付いたスクリプトだけを動かす。理由は src/http/middleware/csp.rs。
            middleware.append(content_security_policy);

            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}

// ★本番の鍵が見本のままなら、起動を止める。
// .env.example の APP_KEY は誰でも読めるので、そのまま本番に出すとログイン状態を偽造される。
// 新しい鍵の作り方は docs/DEPLOY.md。
fn refuse_example_key_in_production(config: &mut Config, _env: &Env) {
    if std::env::args().nth(1).as_deref() == Some("key:generate") {
        return; // 鍵を作るコマンドまで止めると、本番用の鍵が作れなくなる
    }

    let key = config.app.key.as_deref().unwrap_or_default();

    if config.app.env.is_production() && (key.is_empty() || key == EXAMPLE_APP_KEY) {
        panic!(
            "APP_KEY が空、または .env.example の見本のままです。本番用の鍵を作って .env に書いてください(docs/DEPLOY.md)"
        );
    }
}

fn trusted_proxies() -> Vec<String> {
    std::env::var("TRUSTED_PROXIES")
        .unwrap_or_default()
        .split(',')
        .map(str::trim)
        .filter(|proxy| !proxy.is_empty())
        .map(str::to_owned)
        .collect()
}
