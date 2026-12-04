# 環境構築と日々の操作

手元での開発手順です。本番は [DEPLOY.md](DEPLOY.md)、設計の理由は [ARCHITECTURE.md](ARCHITECTURE.md) を見てください。

---

## 必要なもの

| ツール | 用途 |
| --- | --- |
| [Docker Desktop](https://www.docker.com/products/docker-desktop/) | 開発環境のすべて(Rust・Node・MySQL)をコンテナで動かす。**メモリは 4GB 以上**を割り当てる(Settings → Resources) |
| Git | |
| (任意)[rustup](https://rustup.rs/) | VSCode の rust-analyzer 用。実行には不要 |
| (任意)[DBeaver](https://dbeaver.io/) | DB の中身を見る |

> Git が初めてなら、Progate の準備記事([Windows](https://prog-8.com/docs/git-env-win) / [Mac](https://prog-8.com/docs/git-env))の1〜4章を先にどうぞ。

---

## 初回セットアップ

```bash
git clone <リポジトリのURL>
cd <リポジトリ名>                    # clone でできたフォルダ。リポジトリと同じ名前(例:LaravelRust-Template)
cp .env.example .env                 # Windows: Copy-Item .env.example .env
docker compose up --build
```

`.env` は書き換えなくても動きます。**初回は依存クレートのコンパイルで 10〜20 分かかります**(`Compiling ...` が延々と流れるのは正常)。
次の2行が出たら準備完了です。

```text
app-1   | Server running at `http://0.0.0.0:8002`. Press Ctrl+C to stop.
vite-1  |   ➜  Local:   http://localhost:5174/
```

<http://localhost:8002> で環境チェックのページ(「セットアップ完了 🎉」)が出れば成功です。
動作確認用のデータを入れるとタスク画面も試せます。

```bash
docker compose exec app cargo run -- db:seed     # test@example.com / password でログイン
```

> 開くのは **8002**(アプリ)です。5174 は JS / CSS を配る Vite の開発サーバーで、直接開くものではありません。
> `queue` はアプリがマイグレーションを終えて healthy になってから起動します。ログの最後に出るのは正しい順番です。

### コンテナの構成

| サービス | 役割 | ホスト側ポート |
| --- | --- | --- |
| `app` | Laravel for Rust。watchexec が `src/` `database/` の保存を検知して再ビルド → マイグレーション → 再起動(`docker/dev/watch.sh`) | 8002 |
| `queue` | キューのワーカー(`queue:work`)。同じく保存で再ビルド | ― |
| `db` | MySQL 8.4。データは名前付きボリュームに残る | 3312 |
| `vite` | Vite 開発サーバー(HMR) | 5174 |

コンパイル結果(`target/`)と依存クレートは名前付きボリューム(`cargo_target` `cargo_build` `cargo_registry`)に置いています。
Windows のフォルダ上でビルドすると極端に遅くなるためです。

---

## 日々の操作

```bash
docker compose up -d            # 起動(バックグラウンド)
docker compose logs -f app      # ログ(queue / vite / db も同様)
docker compose down             # 停止(DB のデータとビルド結果は残る)
docker compose exec app bash    # app コンテナに入る
```

| 変更したもの | 反映 |
| --- | --- |
| `resources/` の `.tsx` `.css` | 保存した瞬間(HMR。入力中のフォームも保たれる) |
| `.rs`・マイグレーション | 保存 → 数十秒で再ビルド・未適用のマイグレーションを実行・再起動 → ブラウザを再読み込み |
| `.env` | 保存 → app が再ビルドされる。`DB_*` を変えたときは DB の作り直しが必要(下記) |
| `Cargo.toml` | 保存 → 新しいクレートのコンパイル(数分かかることもある)→ 再起動 |
| `package.json` `Dockerfile` `compose.yml` | `docker compose up --build` |

### よく使うコマンド

| やりたいこと | コマンド |
| --- | --- |
| ルート一覧 | `docker compose exec app cargo run -- route:list` |
| マイグレーションを作る | `docker compose exec app cargo run -- make:migration create_posts_table` |
| マイグレーションの状態 | `docker compose exec app cargo run -- migrate:status` |
| DB を作り直してシード(データは消える) | `docker compose exec app cargo run -- migrate:fresh --seed` |
| 定期実行の一覧 | `docker compose exec app cargo run -- schedule:list` |
| 失敗したジョブ | `docker compose exec app cargo run -- queue:failed` |
| コマンド一覧 | `docker compose exec app cargo run -- list` |

---

## データベース

### マイグレーション

`make:migration` で `database/migrations/` に Rust のファイルができます。ビルド時にバイナリへ取り込まれ、保存すれば app が当てます。

- 前進のみ(down はない)。**共有済みのファイルは書き換えず、新しいファイルを足す**
- MySQL は DDL で暗黙にコミットされるので、1ファイルで1テーブルの変更に留める

### シーダー

`database/seeders/mod.rs`。`test@example.com` のユーザーと、未完了18件・完了6件のタスクを作ります。
`Faker::seed(42)` で乱数を固定しているので、何度作り直しても同じ内容になります。

### DBeaver で接続する

| 項目 | 値 |
| --- | --- |
| ホスト / ポート | `localhost` / **3312** |
| データベース | `.env` の `DB_NAME`(既定 `hack_app`) |
| ユーザー / パスワード | `.env` の `DB_USER` / `DB_PASSWORD` |

> 「Public Key Retrieval is not allowed」と出たら、ドライバのプロパティで `allowPublicKeyRetrieval` を `true` に。

### DB がおかしいとき

```bash
docker compose exec app cargo run -- migrate:fresh   # 全テーブルを消して当て直す(データは消える)
docker compose down -v && docker compose up          # ボリュームごと作り直す(データもビルド結果も消える。次は初回と同じ時間)
```

---

## テストと品質チェック

CI(`.github/workflows/ci.yml`)と同じ内容です。

```bash
docker compose exec app cargo test                                 # 絞るなら cargo test --test tasks
docker compose exec app cargo fmt --check                          # 直すときは cargo fmt
docker compose exec app cargo clippy --all-targets -- -D warnings
docker compose exec vite npm run types:check
docker compose exec vite npm run check                             # 自動修正は check:fix
```

- テストは `hack_app_1` `hack_app_2` … のような DB の複製を使い、テストごとに巻き戻します。開発用のデータには触れません。
- 複製を作る権限は、DB ボリュームを初めて作るときに `docker/mysql/init/` が付与します。
- テストの書き方は [Laravelhelp.md](Laravelhelp.md#テスト) と `tests/tasks.rs` を参照。

---

## 依存を追加・更新する

```bash
docker compose exec app cargo add <crate>
docker compose exec vite npm install <package>
```

GitHub に置くと、`.github/dependabot.yml` により月1回、更新のプルリクエストが届きます(Cargo / npm / Docker / Actions)。

`package.json` の `overrides` は、依存の中の依存の版を指定する欄です。
`@modelcontextprotocol/server` と `ws` は、`npm audit` で見つかった脆弱性(古い版)を避けるために修正済みの版を指定しています。
元のパッケージ(`vgpu` / `vite-plus`)が修正版に追いついたら、この2行は消して構いません。`npm audit` で確認できます。

```bash
docker compose exec vite npm audit
```

> **Laravel for Rust(`laravel-rust`)は 1.0 前のベータです。** 0.2 → 0.3 のような更新では API が変わることがあります。
> 上げる前に、新しい版に同梱の `UPGRADE.md` と `docs/upgrade.md` を読んでください。
>
> ```bash
> docker compose exec app sh -c 'ls -d /usr/local/cargo/registry/src/*/laravel-rust-0*'
> ```

---

## トラブルシューティング

### 画面が真っ白

ほぼ確実に Vite が動いていません。`docker compose ps` と `docker compose logs vite` を確認してください。
初回や `down -v` の直後は、vite コンテナの `npm install` が終わるまで(数分)白いままです。

それでも直らないときは `public/hot` が残っていないか確認し、あれば消してください。
Vite の開発サーバーが動いている印のファイルで、残っていると存在しない開発サーバーを読みに行きます。

### `port is already allocated`

8002 / 3312 / 5174 のどれかが使用中です。番号は `compose.yml` の `ports`(Vite は `VITE_PORT` も)で変えられます。

### 入力エラーが英語で出る

ルールに `.message("...")` を付け忘れています。`src/http/handlers/tasks.rs` の `TaskInput` が見本です。

### 「419 画面の有効期限が切れました」

CSRF トークンの期限切れです。再読み込みで直ります。フォームを素の `<form>` で書いているとトークンが付かないので、Inertia の `<Form>` か `router` を使ってください。

### `.rs` を保存しても反映されない

`docker compose logs -f app` に `error[E...]` が出ていれば、コンパイルエラーです(直して保存するまで止まっています)。
`-->` の下がファイルと行、`help:` が直し方の提案です。何も出ていなければ `docker compose restart app`。

### 足したリスナー・定期実行・コマンドが動かない

`src/lib.rs` か親の `mod.rs` に `mod` 行がありますか。コンパイルされないモジュールの `#[listener]` などは、警告なしに無視されます。

### コンパイルが途中で止まる / `Killed`

Docker Desktop のメモリ不足です。Settings → Resources で 4GB 以上にして、`docker compose up` し直してください。

### ビルド結果のボリュームが大きくなりすぎた

Rust の中間生成物は数GBになります。消して作り直せます(次の起動は初回と同じく10分以上。DB のデータは残る)。

```bash
docker compose down
docker volume ls -q --filter name=_cargo_   # 名前を確かめる(頭はフォルダ名の小文字。例:laravelrust-template_cargo_build)
docker volume rm <フォルダ名>_cargo_build <フォルダ名>_cargo_target
docker compose up
```

### テストが `Access denied ... hack_app_1` で失敗する

DB ボリュームが `docker/mysql/init/` より前に作られています。`docker compose down -v` で作り直してください(データは消えます)。
