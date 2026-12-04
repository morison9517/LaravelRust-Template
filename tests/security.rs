// Content-Security-Policy(src/http/middleware/csp.rs)が壊れていないかを確かめるテスト。
// 動かし方: docker compose exec app cargo test security
use laravel::testing::prelude::*;

const POLICY: &str = "content-security-policy";

fn nonce_of(policy: &str) -> Option<String> {
    let start = policy.find("'nonce-")? + "'nonce-".len();
    let end = start + policy[start..].find('\'')?;
    Some(policy[start..end].to_owned())
}

#[laravel::test]
async fn pages_only_run_scripts_that_carry_the_request_nonce(app: Application) {
    let first = app.get("/login").await;
    first
        .assert_ok()
        .assert_header_contains(POLICY, "'strict-dynamic'")
        .assert_header_contains(POLICY, "object-src 'none'");

    let nonce = nonce_of(first.header(POLICY).unwrap_or_default()).expect("the policy carries a nonce");

    let body = first.text();
    for tag in body.split("<script").skip(1).filter_map(|rest| rest.split('>').next()) {
        if tag.contains(r#"type="application/json""#) {
            continue; // Inertia のページデータ。実行されないので nonce は要らない
        }
        assert!(
            tag.contains(&format!(r#"nonce="{nonce}""#)),
            "script tag without the request nonce: <script{tag}>"
        );
    }

    let second = app.get("/login").await;
    assert!(
        !second.header(POLICY).unwrap_or_default().contains(&nonce),
        "the nonce must change with every request"
    );
}
