// 全ページに配る情報(share)。React側では usePage().props で読める。形は resources/js/types/inertia.d.ts。
use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        // ★user は ID・名前・メールだけに詰め直して渡す。モデルをそのまま渡すと、列を足したときに画面へ漏れうるため。
        let user: Option<User> = request.user().await?;
        let user = user.map(|user| json!({ "id": user.id, "name": user.name, "email": user.email }));

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            user => user,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    // ログアウト後に「戻る」ボタンでマイページが見えないよう、履歴を暗号化する(sessions::destroy で鍵を捨てる)。
    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}
