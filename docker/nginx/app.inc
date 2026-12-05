# =============================================================================
# app.inc = HTTP版・HTTPS版の両方から読み込む「中身」の設定
#
#   このフォルダには設定が2枚ある(prod.conf / prod-https.conf)。
#   中身は両方で同じなので、この1枚に書いて両方から読み込んでいる。
#   ★中身を直すときは常にここ1か所。
# =============================================================================

# アップロードの上限。超えると Nginx が 413 で弾く。
client_max_body_size 16M;

# --- 圧縮 ---
# CSS・JS・HTMLは文字の塊なので、送る前に圧縮すると 1/4〜1/5 になる。
gzip on;
gzip_min_length 1024;
gzip_comp_level 6;
# ★text/html は書かなくても常に対象。書くと重複警告が出る。
gzip_types
    text/css
    text/plain
    application/javascript
    application/json
    image/svg+xml;
gzip_vary on;

# --- セキュリティ用のヘッダー ---
# X-Frame-Options と X-Content-Type-Options は Laravel が付けるので、ここでは足りない1つだけを足す。
# Referrer-Policy … 他のサイトへ移るとき、URL のパスやクエリ文字列を渡さない
add_header Referrer-Policy "strict-origin-when-cross-origin" always;

# --- 組み立て済みの画面ファイル(public/build/) ---
# ★ファイル名に中身の指紋が入っている(app-4f2a.js など)。中身が変われば名前も変わるので、
#   ブラウザに「1年間とっておいてよい」と伝えても、直したCSSは必ず届く。
location /build/ {
    proxy_pass http://app:8002;
    proxy_set_header Host $http_host;
    add_header Cache-Control "public, max-age=31536000, immutable";
    access_log off;
}

# --- それ以外は全部 Laravel に渡す ---
location / {
    # "app" は compose.prod.yml のサービス名。Dockerが住所に変換する。
    proxy_pass http://app:8002;

    # ★この4行が無いと、Laravel から見た相手が全部 Nginx になり、HTTPSかどうかも分からなくなる。
    #   Host は $http_host(ポート番号つき)にする。$host だと番号が落ち、送信後の移動先が壊れる。
    #   Laravel側でも TRUSTED_PROXIES が必要(compose.prod.yml で設定済み)。両方要る。
    # ★X-Forwarded-For は後ろに足す($proxy_add_x_forwarded_for)のではなく、Nginx が見た相手で上書きする。
    #   足す形だと、利用者が自分で書いて送った偽のIPが前に残り、アプリの読み方によってはそれを信じてしまう。
    #   ロードバランサーの後ろに置くときは docs/DEPLOY.md の「4. HTTPSにする」を参照(2か所の書き換えが要る)。
    proxy_set_header Host              $http_host;
    proxy_set_header X-Real-IP         $remote_addr;
    proxy_set_header X-Forwarded-For   $remote_addr;
    proxy_set_header X-Forwarded-Proto $scheme;

    proxy_read_timeout 120s;
}
