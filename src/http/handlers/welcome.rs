// =============================================================================
// welcome = 起動直後のデモページ「セットアップ完了」(開発中だけ)
//
//   アプリ・DB・マイグレーションが動いているかを、画面で確かめるための環境チェック。
//   ★本番(APP_ENV=production)では 404 を返す。DBの版などを外に見せないため。
//
//   消したいとき:src/routes/web.rs の welcome::show を自分のハンドラに差し替え、
//   このファイルと resources/js/pages/Welcome.tsx を消す。
// =============================================================================

use laravel::db;
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::models::User;

#[derive(Serialize)]
struct Check {
    ok: bool,
    detail: String,
}

pub async fn show() -> laravel::Result<Page> {
    if laravel::config().app.env.is_production() {
        return Err(laravel::abort(404));
    }

    Ok(inertia::render(
        "Welcome",
        props! {
            laravelVersion => laravel::VERSION,
            database => database_check().await,
            tables => tables_check().await,
        },
    ))
}

async fn database_check() -> Check {
    let version = async {
        let connection = db::default_connection()?;
        db::query!(connection, "SELECT VERSION()")
            .scalar::<String>()
            .await
            .map(Option::unwrap_or_default)
    };

    match version.await {
        Ok(version) => Check {
            ok: true,
            detail: format!("MySQL {version}"),
        },
        Err(error) => Check {
            ok: false,
            detail: error.to_string(),
        },
    }
}

async fn tables_check() -> Check {
    match User::query().count().await {
        Ok(users) => Check {
            ok: true,
            detail: format!("users 表あり(登録 {users} 人)"),
        },
        Err(error) => Check {
            ok: false,
            detail: error.to_string(),
        },
    }
}
