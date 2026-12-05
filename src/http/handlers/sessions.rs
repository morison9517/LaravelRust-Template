// ログインとログアウト(GET/POST /login、POST /logout)。
// 試行制限はメール×IP で 5回/15分(login_limit)。回数は cache 表に置くので、アプリを複数台にしても正しく数えられる。
// 回数は照合の前に数え(rate_limit::attempt)、成功したらそのメールの分だけ消す。照合の後で数えると(check→hit)、
// 同時に送られた分は全部が照合まで進んでしまう。

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::dashboard;
use crate::models::User;

fn login_limit() -> Limit {
    Limit::per(5, 15.minutes())
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(
        required.message("メールアドレスを入力してください。"),
        email.message("メールアドレスの形になっていません。"),
    )]
    email: String,
    #[validate(required.message("パスワードを入力してください。"))]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("Auth/Login", props! {})
}

pub async fn store(auth: Auth<User>, login: ValidRequest<Login>) -> laravel::Result<Redirect> {
    // ★IPだけで数えない。ハッカソン会場のように全員が同じ回線だと、1人の失敗で全員が締め出されるため。
    let key = format!("login:{}|{}", login.email, login.request().ip());

    if let Err(too_many) = rate_limit::attempt(&key, login_limit()).await? {
        let minutes = too_many.retry_after().as_secs().div_ceil(60).max(1);
        invalid!(email => format!("ログインの失敗が続いたため、受け付けを止めています。{minutes}分ほど待ってからやり直してください。"));
    }

    let Some(user) = auth.validate(&login.email, &login.password).await? else {
        invalid!(email => "メールアドレスかパスワードが違います。");
    };

    auth.login(&user).remember(login.remember).await?;
    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    // 戻るボタンでログイン中の画面が見えないようにする。
    inertia.clear_history();

    Ok(Redirect::to("/"))
}
