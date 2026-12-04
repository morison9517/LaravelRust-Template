# Laravel Rust Template

**Laravel for Rust + Inertia (React / TypeScript) + MySQL + Docker** で、実務の Web アプリを始めるためのテンプレートです。

認証・認可・CRUD・ページ分け・キュー・定期実行・テスト・CI・本番構成(Nginx / HTTPS)まで、
**「この通りに足していけばいい」と言える形**で一通り入っています。題材は小さなタスク管理です。

```bash
cp .env.example .env            # Windows: Copy-Item .env.example .env
docker compose up --build       # → http://localhost:8002
docker compose exec app cargo run -- db:seed   # 動作確認用データ(test@example.com / password)
```

> **初回は 10〜20 分かかります**(依存クレートをすべてコンパイルするため)。ビルド結果はボリュームに残るので、2回目からは数十秒〜数分です。
> マイグレーションは起動時(と Rust の保存時)に自動で当たります。詰まったら [docs/SETUP.md](docs/SETUP.md)。

---

## 入っているもの

| 領域 | 内容 | 主な場所 |
| --- | --- | --- |
| 画面 | Inertia v3 + React 19 + TypeScript + Tailwind v4。API を書かずにサーバーの値を props で受け取る | `resources/js/` |
| 認証 | 登録・ログイン・ログアウト・ログイン状態の保持。ログイン試行制限(メール×IP で 5回/15分) | `src/http/handlers/sessions.rs` `registrations.rs` |
| 認可 | `#[policy]`。他人のデータは **403 ではなく 404**(存在を漏らさない) | `src/models/task.rs` |
| CRUD のお手本 | タスクの一覧・作成・編集・削除、完了/未完了の切り替え | `src/http/handlers/tasks.rs` `task_completions.rs` |
| 一覧 | enum による絞り込み(不正な値は既定値に戻る)、決定的な並び順でのページ分け | `tasks.rs` `components/Pagination.tsx` |
| 業務処理 | 複数の入口から呼ぶ処理を `actions/` に分離 | `src/actions/tasks.rs` |
| 非同期 | ドメインイベント → キューで動くリスナー(`#[listener(queued)]`) | `src/events/` `src/listeners/` |
| 定期実行 | 完了から30日たったタスクを毎日削除 | `src/console/mod.rs` |
| DB | MySQL 8.4。前進のみのマイグレーション、型付きクエリ、ファクトリー、再現性のあるシーダー | `database/` `src/models/` |
| テスト | HTTP 機能テスト・権限境界・キューのフェイク・定期処理。テストごとに隔離された DB | `tests/` |
| 品質 | GitHub Actions で rustfmt / clippy(警告はエラー扱い)/ cargo test / tsc / lint・format / 本番ビルド | `.github/workflows/ci.yml` |
| 本番 | 多段ビルドの約180MBイメージ、Nginx、Let's Encrypt、見本の `APP_KEY` での起動を拒否 | `compose.prod.yml` `docs/DEPLOY.md` |

| 技術 | 版 |
| --- | --- |
| Rust / Laravel for Rust | 1.100 / 0.2(**1.0 前のベータ**。上げ方は [docs/SETUP.md](docs/SETUP.md#依存を追加更新する)) |
| Node / React / Inertia / Tailwind / Vite+ | 24 / 19 / 3 / 4 / Vite+ |
| MySQL | 8.4 |
| ポート(ホスト側) | アプリ **8002** / MySQL **3312** / Vite **5174** |

Rust 版の強みは、**間違いの多くがコンパイル時に止まる**ことです。存在しない列での絞り込み、型の合わない代入、
入力構造体で「誰が送れるか」(`#[validate(authenticated)]` など)の書き忘れ、
存在しないポリシーやハンドラの参照は、動かす前にエラーになります。

---

## 全体像

```mermaid
flowchart LR
    B[ブラウザ<br/>React + Inertia] -- "初回: HTML / 2回目以降: JSON" --> A
    subgraph Docker["docker compose(開発)"]
        A[app<br/>Laravel for Rust] --> D[(db<br/>MySQL 8.4)]
        Q[queue<br/>ワーカー] --> D
        V[vite<br/>開発サーバー / HMR]
    end
    B -. "JS / CSS" .-> V
    A -- "jobs 表に積む" --> D
```

1リクエストの流れ(タスクを完了にする場合):

```
POST /tasks/42/completion
 → src/routes/web.rs                 ルート定義(Authenticate グループ = 未ログインは /login へ)
 → handlers::task_completions::store 引数 task: Task でルートモデル結合(無ければ404)
 → TaskPolicy::manage                認可(他人のものなら404)
 → actions::tasks::complete          更新 + TaskCompleted を発行
 → listeners::record_task_completion #[listener(queued)] なのでキューに積まれる(queue コンテナが後で実行)
 → Redirect::back()                  元のURL(絞り込み・ページ番号つき)へ戻す → Inertia が差分だけ再描画
```

設計判断とその理由は **[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)** にまとめています。

---

## フォルダの地図

ルート直下のファイルが多く見えますが、**機能を足すときに開くのは ★ の付いた場所だけ**です。
下に行くほど触る頻度が下がります。いちばん下の段は、ツールが読む設定ファイルです。

```
LaravelRust-Template/
│
│ ★ 機能を足すときに触る ─────────────────────────────
├── src/
│   ├── routes/web.rs        画面のルート。api.rs は /api/*(JSON)
│   ├── http/handlers/       リソースごとのハンドラ。index/create/store/show/edit/update/destroy のみ
│   ├── models/              モデル。スコープ・ポリシー・ファクトリーも同じファイルに置く
│   ├── actions/             複数のハンドラ・ジョブ・定期実行から使う業務処理
│   ├── events/ listeners/   ドメインイベントとリスナー(キュー実行可)
│   └── console/             CLI コマンドと定期実行(mod.rs の #[schedule::tasks])
├── database/                migrations(前進のみ)/ seeders
├── resources/
│   ├── js/pages/            1ファイル = 1画面。inertia::render("Tasks/Index", ..) が pages/Tasks/Index.tsx を指す
│   ├── js/components/       部品。js/layouts/ は共通レイアウト
│   ├── js/types/            props の型(models.ts)と全ページ共通の props(inertia.d.ts)
│   ├── css/app.css          Tailwind の入口
│   └── views/app.html       HTML の外枠(1枚だけ)
├── tests/                   機能テスト(#[laravel::test] で隔離されたアプリとDB)
│
│ 配線(新しいファイルを足したときに数行)─────────────────
├── src/lib.rs               モジュールの一覧。ファイルを足したら、ここか親の mod.rs に mod 行を足す
├── src/app.rs               認証・ルーティング・ミドルウェア・マイグレーションの設定
├── src/http/middleware/     全ページ共通の props(HandleInertiaRequests)・CSP など
├── src/config/              設定の構造体
├── src/main.rs              起動の入口。app.rs を呼ぶだけ
│
│ 環境・運用(たまに)──────────────────────────────
├── compose.yml              開発(app / queue / db / vite)
├── compose.prod.yml         本番(Nginx・HTTPS)
├── Dockerfile               開発と本番のイメージ
├── docker/                  開発の自動再ビルド(watchexec)・MySQL 初期化・本番 Nginx
├── .env.example             設定の見本。コピーして .env にする
├── docs/                    SETUP / ARCHITECTURE / Laravelhelp / DEPLOY
├── .github/                 CI と Dependabot
├── public/                  そのまま配るファイル(favicon・robots.txt)。build/ は npm run build の出力
├── storage/                 ログ・アップロード(中身は Git に入れない)
│
│ ツールが読むもの(ふだん開かない)────────────────────
├── Cargo.toml / Cargo.lock            Rust の依存
├── build.rs                 マイグレーションを足したときに再コンパイルさせる
├── .cargo/ / rustfmt.toml   cargo と整形の設定
├── package.json / package-lock.json   npm の依存
├── vite.config.ts / tsconfig.json     Vite と TypeScript の設定
├── .vscode/                 エディタ設定と推薦拡張
├── AGENTS.md / CLAUDE.md / .agents/   AI エージェント向けの説明とスキル
└── .gitignore ほか          Git・Docker が読む除外設定
```

`#[listener]` `#[schedule::tasks]` `#[command]` は**コンパイルされたモジュールから自動で見つかります**。
新しいファイルを足したら、`src/lib.rs` か親の `mod.rs` に `mod` 行を足すのを忘れないでください(忘れると警告なしに無視されます)。

---

## 機能の足し方(タスク機能をなぞる)

新しいリソース(例:`projects`)は、タスク機能と同じ順で足すと迷いません。

| # | やること | 見本 |
| --- | --- | --- |
| 1 | マイグレーションを作る:`docker compose exec app cargo run -- make:migration create_projects_table` | `database/migrations/2026_12_04_000000_create_tasks_table.rs` |
| 2 | モデル・スコープ・ポリシー・ファクトリーを1ファイルに書き、`src/models/mod.rs` から公開する | `src/models/task.rs` |
| 3 | ハンドラを書く。入力は `#[laravel::input(fills = Project)]`、メッセージは日本語 | `src/http/handlers/tasks.rs` |
| 4 | 7つの動詞に収まらない操作は**別リソース**にする(`publish` などの独自動詞を足さない) | `src/http/handlers/task_completions.rs` |
| 5 | ルートを足す:`resource!(projects);` | `src/routes/web.rs` |
| 6 | 画面を足す。props の型は `types/models.ts` に | `resources/js/pages/Tasks/` |
| 7 | テストを書く:未ログイン / 他人のデータ / 不正な入力 / 正常系 | `tests/tasks.rs` |

保存すると app コンテナが再ビルドされ、新しいマイグレーションも当たります。

> 一度共有したマイグレーションは書き換えず、新しいファイルを足してください(当て済みの環境には反映されないため)。

---

## 品質チェック

CI(`.github/workflows/ci.yml`)と同じことを手元で実行できます。

```bash
docker compose exec app cargo fmt --check
docker compose exec app cargo clippy --all-targets -- -D warnings
docker compose exec app cargo test            # 絞るなら cargo test --test tasks
docker compose exec vite npm run types:check
docker compose exec vite npm run check          # 自動修正は check:fix
```

テストは DB の複製(`<DB名>_1` `<DB名>_2` …)を使い、テストごとに巻き戻します。
時刻は `app.travel(...)` で進められ、キューは `queue::fake()` で「積まれたか」だけを確かめられます。

---

## お手本機能を外すとき

タスク機能を残す必要はありません。自分のアプリに置き換えるときは、次をまとめて消します。

- `src/models/task.rs`(`mod.rs` の行も)、`src/actions/tasks.rs`、`src/events/mod.rs` と `src/listeners/mod.rs` の該当部分
- `src/http/handlers/tasks.rs` `task_completions.rs`(`mod.rs` の行も)と `src/routes/web.rs` の該当行、`src/console/mod.rs` の該当行
- シーダーのタスク部分
- `resources/js/pages/Tasks/` `components/TaskForm.tsx`、`Dashboard.tsx` と `AppLayout.tsx` のタスク部分、`src/http/handlers/dashboard.rs` の集計
- `tests/tasks.rs` `tests/task_completions.rs` `tests/dashboard.rs`

マイグレーションは**消さずに**、`drop_tasks_table` を足して表を落とします(すでに当てた環境があるため)。

起動直後の `/` は環境チェック用のデモページです(本番では 404)。`src/routes/web.rs` の `welcome::show` を差し替えると消えます。

---

## ドキュメント

| | 内容 |
| --- | --- |
| [docs/SETUP.md](docs/SETUP.md) | 環境構築・日々の操作・DB・テスト・トラブルシューティング |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | リクエストの流れと設計判断(なぜこの形か) |
| [docs/Laravelhelp.md](docs/Laravelhelp.md) | Laravel for Rust の書き方の早見表 |
| [docs/DEPLOY.md](docs/DEPLOY.md) | 本番構成・HTTPS・運用 |

フレームワークの公式ドキュメント(英語):<https://laravel.com/rust/docs>。
インストール済みの版と同じものが Cargo のレジストリにも入っています([docs/Laravelhelp.md](docs/Laravelhelp.md))。

`AGENTS.md` と `.agents/` は AI コーディング支援向けの説明です(Laravel 公式が同梱。消しても動作に影響しません)。

---

## ライセンス

MIT License([LICENSE.md](LICENSE.md))。もとになった Laravel for Rust のひな型も MIT です。
