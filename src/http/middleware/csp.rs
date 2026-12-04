//! Content-Security-Policy:このページで動いてよいスクリプトを、ブラウザに伝える。
//! 万一、利用者の入力に `<script>` が紛れ込んでも、ブラウザが動かさない(XSS の被害を止める最後の壁)。
//!
//! リクエストごとに使い捨ての合言葉(nonce)を作り、合言葉の付いた `<script>` だけを許す。
//! `vite(...)` と `vite_react_refresh()` が書くタグには自動で付くので、ふだんは何もしなくてよい。
//! ★`resources/views/app.html` に `<script>` を直接書くときは `nonce="{{ csp_nonce() }}"` を付ける。
//! 付け忘れると、ブラウザの開発者ツールの Console に「Content Security Policy」と出て動かない。
//!
//! 書き方は Laravel for Rust の docs/templates.md「Content Security Policy nonces」のとおり。
//! ただし style-src は絞らない。開発中の Vite は CSS を `<style>` として差し込むので、絞ると画面が崩れる。

use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::view;

#[middleware]
pub async fn content_security_policy(request: Request, next: Next) -> Response {
    // OS の乱数から作る。予測できる乱数だと、攻撃者が合言葉を当てられる。
    let nonce = laravel::str::random(32);

    view::use_csp_nonce(&nonce);

    let response = next.run(request).await;

    // 'strict-dynamic' … 合言葉付きのスクリプトが読み込む部品(画面ごとの JS)も許す。
    // object-src 'none' / base-uri 'none' … プラグインと <base> の書き換えで抜け道を作らせない。
    response.with_header(
        "content-security-policy",
        format!("script-src 'nonce-{nonce}' 'strict-dynamic'; object-src 'none'; base-uri 'none'"),
    )
}
