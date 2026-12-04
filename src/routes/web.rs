// =============================================================================
// routes/web.rs = 画面のルート定義(URL → ハンドラ・ミドルウェア)
//
//   リソースを足すときは resource! を1つ足し、src/http/handlers/<resource>.rs にハンドラを書く。
//   ログイン必須のものは Authenticate のグループの中に書く。
// =============================================================================

use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{dashboard, registrations, sessions, task_completions, tasks, welcome};

pub fn routes(route: &mut Router) {
    // デモページ(開発中だけ)。自分のトップページができたら差し替える。
    route.get("/", welcome::show);

    // ログインしていない人だけ(ログイン済みならマイページへ移す)
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);
    });

    // ログインしている人だけ(していなければログイン画面へ移す)
    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);

        // index / create / store / edit / update / destroy(show は作っていない)
        resource!(tasks);
        // 完了は独自の動詞を足さず、サブリソースの store / destroy で表す
        route.post("/tasks/{task}/completion", task_completions::store);
        route.delete("/tasks/{task}/completion", task_completions::destroy);

        route.post("/logout", sessions::destroy);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
