// 新規登録(GET/POST /register)。登録後はそのままログインする。
// password 列は PasswordHash 型なので、create! がハッシュにしてから保存する(平文を DB に置かない)。

use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct SignUp {
    #[validate(
        required.message("名前を入力してください。"),
        max_length(255).message("名前は :max 文字までです。"),
    )]
    name: String,
    #[transform(lowercase)]
    #[validate(
        required.message("メールアドレスを入力してください。"),
        email.message("メールアドレスの形になっていません。"),
        unique(User::email).message("このメールアドレスは登録済みです。"),
    )]
    email: String,
    #[validate(
        required.message("パスワードを入力してください。"),
        password.message("パスワードは8文字以上にしてください。"),
        confirmed.message("確認用のパスワードが一致しません。"),
    )]
    password: Password,
}

pub async fn create() -> Page {
    inertia::render("Auth/Register", props! {})
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<SignUp>) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    auth.login(&user).await?;

    inertia::flash("toast", "登録しました。ようこそ!")?;

    Ok(redirect!(dashboard::show))
}
