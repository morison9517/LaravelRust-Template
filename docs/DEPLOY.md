# 本番に出す手順

このファイルは**サーバーにアプリを載せるとき**に見る紙です。日々の開発は [SETUP.md](SETUP.md) を見てください。

> ★**本番前に一度、必ず練習してください。** 公開する当日に初めて打つのは危険です。

---

## 開発と本番の違い(先に頭に入れておくこと)

| | 開発 | 本番 |
| --- | --- | --- |
| 使うファイル | `compose.yml` | **`compose.prod.yml`** |
| イメージ | Rust本体 + watchexec(数GB) | **実行ファイル1個 + ビルド済みのフロント(約180MB)** |
| 画面 | Vite の開発サーバー | **組み立て済みのファイル**(Vite は動かない) |
| コードの反映 | 保存したら即 | **build し直したとき** |
| サービス | app / queue / vite | **app / queue / scheduler / nginx** |
| DBのポート | PCから見える(3312) | **開けない** |
| エラー画面 | 詳しく出る | **出ない(内部情報が漏れるため)** |
| デモページ(`/`) | 出る | **404**(自分のトップページに差し替えるまで) |

`APP_ENV=production` と `APP_DEBUG=false` は **`compose.prod.yml` が強制で入れます。** `.env` が開発用のままでも本番の動きになります。

---

## 1. 準備(初回だけ)

### ① サーバーに Docker を入れる

```bash
docker version
docker compose version
```

> ★**Rust の本番用のコンパイルはとても重く、メモリ2GB未満のサーバーではほぼ確実に途中で止まります。** 初回は20分以上かかることもあります。
> 4GB以上のサーバーを使うか、下の「時々502になる」にあるスワップを先に用意してください。
> サーバーでビルドしない方法(手元のPCやGitHubで作ったイメージを持っていく)は、上級者向けなのでここでは扱いません。

### ② コードを置く

```bash
git clone <リポジトリのURL>
cd <リポジトリ名>    # clone でできたフォルダ。リポジトリと同じ名前(例:LaravelRust-Template)
```

### ③ `.env` を作る

```bash
cp .env.example .env
```

**そして必ず中身を書き換えます。**

| 項目 | 本番で入れる値 |
| --- | --- |
| `APP_KEY` | **本番用の鍵**(下のコマンドで作る) |
| `APP_URL` | **実際に開くURL**(例:`http://203.0.113.10` や `https://app.example.com`) |
| `DB_PASSWORD` / `DB_ROOT_PASSWORD` | **開発用と違うパスワード** |

鍵はアプリ自身に作らせます(サーバーで1回だけ。表示された `base64:...` を `APP_KEY=` の後ろに貼る)。

```bash
docker compose -f compose.prod.yml build app
docker compose -f compose.prod.yml run --rm --no-deps app ./app key:generate --show
```

> ★`APP_KEY` が見本のまま(または空)だと、アプリは**起動を拒否します。** 見本の値はGitHubで誰でも読めるので、
> そのまま動かすとログイン状態を偽造されるためです。
>
> ★`APP_URL` が実際のURLと違うと、**全ページが 400(Bad Request)になります。**
> Laravel は本番では「`APP_URL` 宛ての訪問」しか受け付けないためです(偽の宛先を使った攻撃を防ぐ仕組み)。

---

## 2. 起動する

```bash
docker compose -f compose.prod.yml up -d --build
```

**`-f compose.prod.yml` を毎回付けます。** 忘れると開発用が起動します。初回は15〜30分かかります。

```bash
docker compose -f compose.prod.yml ps
```

`db` `app` `queue` `scheduler` `nginx` の5つが `running` なら成功です。
**DBの表を作るコマンドは要りません。** アプリが起動のたびに、まだ当てていない変更だけを当てます。

### 開いて確認

`http://<サーバーのアドレス>/login` を開きます。最初の利用者は `/register` から普通に作ってください。

> ★`/`(トップページ)は、自分たちのページに差し替えるまで **404 になります。** デモを本番に出さないためで、故障ではありません。

---

## 3. コードを直したとき

```bash
git pull
docker compose -f compose.prod.yml up -d --build
```

**この2行だけです**(2回目からはビルドキャッシュが残っているので、数分で済みます)。マイグレーションも起動時に自動で当たり、キューのワーカー(queue)も新しいコードで起動し直します。

> ★**本番で一度当てた履歴ファイルは、書き換えないでください。** 書き換えても本番のDBには反映されません。
> 変えたいときは新しい履歴ファイルを足します(README の「機能の足し方」)。

---

## 4. HTTPSにする

練習の段階では `http://` のままで構いません。**本番では必ずHTTPSにします。**
サーバー1台なら Let's Encrypt(無料)で、設定はこのテンプレートに用意済みです。

> **ロードバランサー(AWS の ALB など)を使う場合**
>
> HTTPSはAWS側で終わらせて、サーバーにはHTTPで届きます。`prod.conf`(HTTP版)を使いますが、
> **そのままでは正しく動きません。** Nginx から見た相手がすべてロードバランサーになり、
> 元がHTTPSだったことも伝わらないためです。放っておくと、セッションのクッキーに `Secure` 属性が付かず、リダイレクト先も `http://` になります。試行制限のIPもすべてロードバランサーのものになります。
>
> `docker/nginx/app.inc` の `location / {` の中を、次のように書き換えます。
>
> ```nginx
> # ① 足す:ロードバランサーが書いた「本当の相手」を信じる。10.0.0.0/16 は自分の VPC の範囲に置き換える
> set_real_ip_from 10.0.0.0/16;
> real_ip_header   X-Forwarded-For;
>
> # ② 書き換える:「元はHTTPSだった」をロードバランサーから受け継ぐ($scheme から置き換え)
> proxy_set_header X-Forwarded-Proto $http_x_forwarded_proto;
> ```
>
> ★サーバーのセキュリティグループは、ロードバランサーからの通信だけを通すようにします。
> 直接つながる状態だと、②の値を誰でも偽れます。

### 先に確かめること(★ここを飛ばすと必ず失敗します)

- **ドメインのAレコードが、このサーバーのIPを指していること**(`nslookup 自分のドメイン`)
- **80番と443番が外から入れること**(AWSならセキュリティグループ)。★証明書の確認は80番(HTTP)で来ます

### ① HTTPのまま起動しておく

`.env` の `APP_URL` を `http://自分のドメイン` にして起動し、開けることを確認します。

### ② まず練習で取ってみる(★これを先にやる)

```bash
docker compose -f compose.prod.yml run --rm certbot certonly --webroot -w /var/www/certbot -d 自分のドメイン --email 自分のメールアドレス --agree-tos --no-eff-email --dry-run
```

Let's Encrypt には「同じ内容は1週間に5回まで」の制限があります。`--dry-run`(練習)は数えられないので、ここで何度でも試せます。
`The dry run was successful` と出たら次へ。

### ③ 本物を取る

上のコマンドから `--dry-run` を外して、もう一度実行します。`Successfully received certificate.` で成功です。

### ④ HTTPSに切り替える

**`.env` の2行を直すだけです。**

```
HTTPS_DOMAIN=自分のドメイン
APP_URL=https://自分のドメイン
```

```bash
docker compose -f compose.prod.yml up -d
```

`https://自分のドメイン` で鍵マークが付けば成功です。`http://` で開いても自動でHTTPSへ移ります。

> ログイン状態の Cookie は、**HTTPSで来たときだけ自動で「HTTPS専用」になります**(Laravel 付属の機能)。Gin版のような切り替えの設定はありません。
>
> 起動しないときは `docker compose -f compose.prod.yml logs nginx` を見てください。`cannot load certificate` なら `HTTPS_DOMAIN` の打ち間違いです。
> **`HTTPS_DOMAIN` を空に戻して `up -d` すれば、HTTPのサイトとしてすぐ復帰します。**

### ⑤ 自動更新を仕掛ける

証明書は90日で切れます。サーバーの `crontab -e` に1行足します(`/path/to/app` は自分の置き場所)。

```
0 3,15 * * * cd /path/to/app && docker compose -f compose.prod.yml run --rm certbot renew --quiet && docker compose -f compose.prod.yml exec -T nginx nginx -s reload
```

### ⑥ 数日待ってから HSTS を有効にする

`docker/nginx/prod-https.conf` の最後のコメントアウトを外すと、ブラウザが「今後HTTPSでしか開かない」と覚えます。
**一度覚えさせると1年間取り消せません。** 自動更新が実際に1回回ったのを確かめてから外してください。

---

## 5. よく使うコマンド

| やりたいこと | コマンド |
| --- | --- |
| 起動 | `docker compose -f compose.prod.yml up -d --build` |
| 停止 | `docker compose -f compose.prod.yml down` |
| 状態を見る | `docker compose -f compose.prod.yml ps` |
| ログを見る | `docker compose -f compose.prod.yml logs -f app` |
| 表の履歴の状態 | `docker compose -f compose.prod.yml exec app ./app migrate:status` |
| 失敗したジョブ | `docker compose -f compose.prod.yml exec app ./app queue:failed` |

> ★`down -v` は**絶対に打たないでください。** DBのデータ・利用者が上げたファイル・証明書が全部消えます。

---

## 6. 本番のDBをDBeaverで見たいとき

本番はDBのポートを開けていません。DBeaver の「SSH」タブでサーバーにSSH接続し、その先で
ホスト `db` ではなく、次のコマンドで分かるDBコンテナのアドレスに `3306` で繋ぎます。

```bash
docker inspect -f '{{range .NetworkSettings.Networks}}{{.IPAddress}}{{end}}' $(docker compose -f compose.prod.yml ps -q db)
```

---

## 7. 困ったとき

### 全ページが 400(Bad Request)

`.env` の `APP_URL` が、ブラウザで開いているURLと違います。直して `docker compose -f compose.prod.yml up -d`。

### 起動しない / 起動してすぐ落ちる

```bash
docker compose -f compose.prod.yml logs app
```

`APP_KEY が空、または .env.example の見本のままです` と出ていれば、1の③で鍵を作ってください。

### 画面が真っ白

ブラウザの開発者ツール(F12)の Console を見てください。`/build/assets/...` が 404 なら、組み立てに失敗しています。
`docker compose -f compose.prod.yml build --no-cache app` で組み立て直してください。

### 時々502になる / しばらく待つと勝手に直る

メモリ不足でOSがコンテナを止めています(1GBのサーバーでよく起きる)。MySQL の節約設定は `compose.prod.yml` に入っています。
足りなければスワップを2GB用意します(サーバー側で1回だけ)。

```bash
sudo fallocate -l 2G /swapfile && sudo chmod 600 /swapfile && sudo mkswap /swapfile && sudo swapon /swapfile
echo '/swapfile none swap sw 0 0' | sudo tee -a /etc/fstab
```

### アクセス元のIPが全部同じに見える / HTTPSなのにログインが保たれない

Nginx の情報を信用する設定(`TRUSTED_PROXIES`)が効いていません。`compose.prod.yml` の `TRUSTED_PROXIES: 172.16.0.0/12` を消していないか確かめてください。

---

## 8. 本番に出す前のチェックリスト

- [ ] `APP_KEY` を本番用に作った(見本のままでない)
- [ ] `APP_URL` が実際のURLになっている
- [ ] `DB_PASSWORD` / `DB_ROOT_PASSWORD` を開発用から変えた
- [ ] `/` を自分たちのトップページに差し替えた
- [ ] HTTPS にした(`HTTPS_DOMAIN` と `APP_URL` の両方)
- [ ] 証明書の自動更新を cron に入れた
- [ ] サーバーのファイアウォールで、22・80・443 以外を閉じた
