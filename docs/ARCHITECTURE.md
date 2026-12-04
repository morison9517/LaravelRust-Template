# アーキテクチャと設計判断

このテンプレートが「なぜこの形なのか」をまとめます。変えるときは、ここに書いた理由が自分のアプリにも当てはまるかを先に確かめてください。

---

## 1. リクエストの流れ

```mermaid
sequenceDiagram
    participant B as ブラウザ(React)
    participant R as ルート / ミドルウェア
    participant H as ハンドラ
    participant P as ポリシー
    participant A as actions
    participant DB as MySQL
    participant Q as queue ワーカー

    B->>R: POST /tasks/42/completion(Inertia の XHR)
    R->>R: セッション・CSRF・Authenticate
    R->>H: task_completions::store
    H->>DB: 引数 task: Task でルートモデル結合(無ければ 404)
    H->>P: user.authorize(TaskPolicy::manage, &task)
    P-->>H: 他人のタスクなら deny_as_not_found(404)
    H->>A: actions::tasks::complete
    A->>DB: UPDATE tasks
    A->>DB: TaskCompleted → record_task_completion を jobs 表へ
    H-->>B: リダイレクト → 元のURL → Inertia が props だけ取り直して再描画
    Q->>DB: ジョブを取り出して実行
```

| 層 | 置き場所 | 責務 | 書かないこと |
| --- | --- | --- | --- |
| ルート | `src/routes/web.rs` | URL・ミドルウェアの範囲 | 処理 |
| ハンドラ | `src/http/handlers/<resource>.rs` | 入力の受け取り → 認可 → 処理の呼び出し → 応答 | 複数手順の業務ロジック |
| ポリシー | `src/models/<model>.rs` の `#[policy]` | 「この人がこれを操作できるか」 | DB更新 |
| actions | `src/actions/<domain>.rs` | 複数の入口から使う業務処理、イベント発行 | HTTP の知識 |
| モデル | `src/models/` | 構造体・スコープ(再利用する検索条件)・ファクトリー | 振る舞いの集約(Active Record 的な肥大化) |
| リスナー/ジョブ | `src/listeners/` `src/jobs/` | 応答を待たせたくない後続処理 | 応答に必要な処理 |

---

## 2. 設計判断

### 画面は Inertia + React(SPA + API にしない)

- **理由**:ルーティング・認証・認可・バリデーションをサーバー側に一本化できる。JSON API の設計、トークン管理、クライアント側ルーター、サーバー状態のキャッシュが要らない。
- **代償**:ネイティブアプリなど別クライアントからも使うなら、`src/routes/api.rs` に JSON API を別に用意する必要がある。
- **補足**:`encrypt_history(true)`(`src/http/middleware/handle_inertia_requests.rs`)により、ログアウト後にブラウザの「戻る」で前の利用者の画面が見えない。

### ハンドラは7つの動詞だけ。それ以外は別リソースにする

- 「完了にする」を `tasks::complete` ではなく `task_completions::store` / `destroy`(`POST` / `DELETE /tasks/{task}/completion`)にしている。
- **理由**:各モジュールが小さく予測しやすい形に保たれ、ルート・テスト・権限の置き場所が機械的に決まる。独自動詞は増えるほど一貫性が崩れる。

### 他人のデータは 404。認可は検証より先

- `TaskPolicy::manage` は所有者以外に `Access::deny_as_not_found()` を返す。
- **理由**:403 だと「そのIDのデータは存在する」ことが分かり、IDの総当たりで他人のデータの有無を探れてしまう。
- `tasks::update` は `Valid<T>` ではなく、認可のあとに `request.validate()` を呼ぶ。`Valid<T>` は引数の時点で検証が走るため、他人のタスクに不正な入力を送ると 404 ではなく検証エラーが返ってしまう。
- 一覧は `Task::owned_by(&user)` で最初から自分のものだけを取る。**認証(ログイン済み)と認可(その操作をしてよいか)は別物**で、入力チェックも認可の代わりにはならない。

### 入力は「埋めてよい列」だけを型で決める

- `#[laravel::input(fills = Task)]` の構造体にある列だけが `create!` / `update!` で書き込まれる。`user_id` や `completed_at` を送られても無視される(マスアサインメント対策)。
- `#[validate(authenticated)]` のように「誰が送れるか」を書かない入力構造体はコンパイルできない。

### 業務処理は `actions/` に、遅い後続処理はキューに

- `actions::tasks::complete` は「更新 + イベント発行」をひとまとめにし、画面・API・コマンドのどこから呼んでも同じ結果にする。
- 通知・集計・外部 API のような後続処理は `#[listener(queued)]` でキューに回す。応答時間が外部要因に左右されなくなり、失敗時はリトライできる。
- キューのドライバは **database**(MySQL の `jobs` 表)。Redis を足さずに済み、トランザクション内で発行してもコミット後にだけ積まれる。

### 一覧:enum の絞り込みと決定的な並び順

- `?status=` は `Status` enum(`open` / `completed` / `all`)に読み込む。`#[laravel::query]` は寛容なので、不正な値は捨てられて既定値に戻る(400 にしない)。**ユーザー入力を列名や SQL に直接使わない。**
- 並び順は `latest(Task::created_at)` + `Task::id.desc()`。同時刻の行があってもページをまたいで重複・欠落しない。
- ページのリンクは `appends(&filters)` で絞り込みを保つ。完了の切り替えや削除は `Redirect::back()` で元のURLへ戻すので、ページ番号も保たれる。

### マイグレーションは前進のみ

- Laravel for Rust には down(巻き戻し)がない。**共有済みのマイグレーションは書き換えず、新しいファイルを足す。**
- MySQL は DDL で暗黙にコミットされるため、1ファイル1テーブル変更にしておく(途中で失敗したときの状態が分かりやすい)。
- マイグレーションは Rust のファイルで、バイナリに埋め込まれる。開発中は app コンテナが起動のたびに `migrate --force` を実行する(`docker/dev/watch.sh`)。本番も起動時に当てる(`compose.prod.yml`)。

### 時刻は `laravel::now()`

- `SystemTime::now()` などを直接使わない。テストで `app.travel(...)` すると、アプリ全体の時計がまとめて進む(ログイン試行制限・30日後の自動削除のテストがこれで書ける)。

### テスト:本物の DB、フェイクは外部への副作用だけ

- `#[laravel::test]` がテストごとに DB の複製(`<DB名>_1` …)を使い、終わると巻き戻す。並列でも互いに干渉しない。
- クエリはモックしない。キュー・メール・通知などの**外に出ていくもの**だけをフェイクにする(`queue::fake()`)。
- エンドポイントごとに「未ログイン / 他人のデータ / 不正な入力 / 正常系」の4つを押さえる。
- 定期実行は `actions::tasks::prune_completed()` を直接呼んで確かめる(スケジューラーを通さない)。

### 配線は半分明示、半分自動

- ルート・ミドルウェア・認証は `src/app.rs` に明示的に書く。マイグレーションは `database/migrations/` に置けば取り込まれる。
- `#[listener]` `#[schedule::tasks]` `#[command]` `#[job]` は、**コンパイルされたモジュールから自動で見つかる**。新しいファイルは `src/lib.rs` か親の `mod.rs` に `mod` 行を足さないと、警告なしに無視される。

---

## 3. セキュリティの既定値

| 対策 | 実装 |
| --- | --- |
| CSRF | Laravel 標準。Inertia の `<Form>` / `router` が自動でトークンを送る |
| パスワード | bcrypt(`PasswordHash`)。`password` / `remember_token` は `#[serde(skip)]` で画面に出さない |
| 共有 props | `HandleInertiaRequests::share` で **ID・名前・メールだけ**を詰め直して渡す |
| マスアサインメント | `#[laravel::input(fills = Model)]` にある列だけを書き込む |
| ログイン試行制限 | メール×IP で 5回/15分(`src/http/handlers/sessions.rs`) |
| 本番の鍵 | 見本の `APP_KEY` のまま本番で起動すると panic(`key:generate` だけ例外) |
| CSP | リクエストごとの nonce を付けた `script-src`(`src/http/middleware/csp.rs`。開発中も効く)。`app.html` に `<script>` を書くなら `nonce="{{ csp_nonce() }}"` を付ける。`style-src` は絞らない(開発中の Vite が `<style>` を差し込むため) |
| プロキシ | `TRUSTED_PROXIES` の範囲からの `X-Forwarded-*` だけを信用 |
| デモページ | 本番では 404(DB の版などを外に出さない) |

---

## 4. 意図的に入れていないもの

| もの | 理由 / 足すなら |
| --- | --- |
| パスワード再設定・メール確認 | メール送信の設定が要る。Laravel 標準の機能で足せる(公式 docs の `passwords.md` `verification.md`) |
| Redis | 小〜中規模では MySQL の表(セッション・キャッシュ・キュー)で足りる。`Cargo.toml` の `redis` フィーチャーと `.env` の切り替えで移れる |
| OpenTelemetry | `opentelemetry` フィーチャーを有効にして `OTEL_*` を設定する(公式 docs の `tracing.md`) |
| SSR | ログイン後に使うアプリでは不要。公開ページの検索対策が要るなら `npm run build:ssr` |
| リポジトリ層・独自の DI | Laravel for Rust の流儀(型付きクエリを直接 + `Inject<T>`)に従う。必要になってから足す |
