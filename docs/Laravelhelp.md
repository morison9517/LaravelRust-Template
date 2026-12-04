# Laravel for Rust 早見表

このテンプレートでよく書くものだけを、実際のコードの場所と一緒にまとめています。
Laravel(PHP)や他の Rust フレームワーク(axum など)とは API が違うので、記事を読むときは注意してください。

> **公式ドキュメント**:<https://laravel.com/rust/docs>(英語)。インストール済みの版と同じものが手元にあります。
>
> ```bash
> docker compose exec app sh -c 'ls -d /usr/local/cargo/registry/src/*/laravel-rust-0*/docs'
> ```

---

## 前提として知っておくこと

| | |
| --- | --- |
| 自動探索はコンパイルされたものだけ | `#[listener]` `#[schedule::tasks]` `#[command]` `#[job]` は自動で見つかる。ただし `mod` 行が無いファイルは警告なしに無視される |
| ハンドラは引数で受け取る | ログイン中のユーザー(`Authenticated<User>`)、URL のモデル(`task: Task`)、検証済みの入力(`Valid<T>`)、クエリ(`Query<T>`) |
| 失敗は `?` | 入力エラー(フォームに戻る)・404・403 などは `laravel::Result` の `?` で自動的に振り分けられる |
| 時刻は `laravel::now()` | `SystemTime::now()` は使わない(テストで時計を進められなくなる) |
| axum の抽出子は使わない | `Form<T>` `Json<T>` `Query<T>`(axum 版)はエラー処理を通らない。Laravel の `Valid<T>` / `Query<T>` を使う |

---

## ハンドラ

見本:`src/http/handlers/tasks.rs`

```rust
pub async fn store(
    user: Authenticated<User>,
    Valid(input): Valid<TaskInput>,       // 失敗するとフォームに戻ってエラーが出る。必ず最後の引数
) -> laravel::Result<Redirect> {
    create!(Task { user_id: user.id, ..input }).await?;

    inertia::flash("toast", "タスクを追加しました。")?;

    Ok(redirect!(index))
}

pub async fn edit(user: Authenticated<User>, task: Task) -> laravel::Result<Page> {
    user.authorize(TaskPolicy::manage, &task).await?;   // 他人のものなら 404

    Ok(inertia::render("Tasks/Edit", props! { task }))
}
```

| 返すもの | 用途 |
| --- | --- |
| `inertia::render("Tasks/Index", props! { tasks, filters })` | `resources/js/pages/Tasks/Index.tsx` を props 付きで描画 |
| `redirect!(index)` / `Redirect::to("/")` | フォーム送信後は必ずリダイレクト。`redirect!` はハンドラ名で指すので、URL を変えても追従する |
| `Redirect::back()` | 元のURL(クエリ文字列つき)へ戻る |
| `Json(value)` | `src/routes/api.rs` 側の API |
| `laravel::abort(404)` | エラーページ |

- モジュールは**リソースごと**。関数は `index / create / store / show / edit / update / destroy` だけ。
- 収まらない操作は別リソースに:「完了にする」= `task_completions.rs` の `store` / `destroy`。
- 複数の入口から使う処理は `src/actions/` に出す(`src/actions/tasks.rs`)。

### ルート

```rust
route.middleware(Authenticate).group(|route| {
    resource!(tasks);   // tasks モジュールにある関数の分だけルートができる(show が無ければ作らない)
    route.post("/tasks/{task}/completion", task_completions::store);
    route.delete("/tasks/{task}/completion", task_completions::destroy);
});
```

`{task}` の名前と、ハンドラの引数 `task: Task` が対応します(無い ID は自動で 404)。`route:list` で確認できます。

---

## 入力

```rust
#[laravel::input(fills = Task)]     // Task の列のうち、ここにあるものだけ書き込める
#[validate(authenticated)]          // 誰が送れるか。書き忘れるとコンパイルエラー
pub struct TaskInput {
    #[validate(
        required.message("タイトルを入力してください。"),
        max_length(255).message("タイトルは255文字までです。"),
    )]
    pub title: String,
    pub notes: Option<String>,      // 任意の項目は Option(空欄は None で届く)
}
```

- `.message(...)` を付けないと英語になる。フィールド名 = フォームの `name`。
- 前後の空白除去と「空文字 → None」は標準ミドルウェアが済ませてから届く。
- 認可を検証より先にしたいときは、`Valid<T>` の代わりに `request: Request` を受け取り、認可のあとで `request.validate::<T>().await?`(`tasks::update`)。
- クエリ文字列は `#[laravel::query]` の構造体 + `Query(filters): Query<Filters>`。不正な値は捨てられて既定値に戻る(`tasks.rs` の `Filters`)。
- メールアドレスの小文字化は `#[transform(lowercase)]`、重複チェックは `unique(User::email)`(`registrations.rs`)。

---

## モデルとクエリ

見本:`src/models/task.rs`(モデル → ポリシー → ファクトリーの順に1ファイル)

```rust
#[model]
pub struct Task {
    pub id: u64,
    pub user_id: u64,
    pub notes: Option<String>,              // NULL 可は Option
    pub completed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,              // 遅延読み込みはしない。必要なら .with(Task::user)
}

impl Task {
    pub fn is_open() -> Condition {         // スコープ。列名と同じ名前は付けられない
        Task::completed_at.is_null()
    }
}
```

| 操作 | 書き方 |
| --- | --- |
| 一覧 | `Task::query().filter(Task::owned_by(&user) & Task::is_open()).latest(Task::created_at).order_by(Task::id.desc()).get().await?` |
| 条件を付けたり付けなかったり | `.filter(Option<Condition>)`(`None` なら条件なし) |
| ページ分け | `...paginate(10).await?.appends(&filters)`(`page` クエリを読む。並び順は一意になるよう `id` も足す) |
| 件数 | `...count().await?` |
| URL から1件 | ハンドラの引数に `task: Task`(無い・数字でない → 404) |
| 作成 / 更新 / 削除 | `create!(Task { .. })` / `update!(task { title: "..." })` / `task.delete()` |
| 一括削除 | `Task::query().filter(Task::completed_at.lt(cutoff)).delete().await?` |

列は `Task::completed_at` のような**型付きの定数**で書くので、存在しない列や型の違う値はコンパイルで止まります。
秘密の列(パスワードなど)には `#[serde(skip)]` を付ける。付け忘れると Inertia の props に載って画面に届く。

### マイグレーション

```rust
tx.schema()
    .create("tasks", |table| {
        table.id();
        table.foreign_id("user_id").constrained().cascade_on_delete();
        table.string("title");
        table.timestamp("completed_at").nullable();
        table.timestamps();
        table.index(["user_id", "completed_at"]);
    })
    .await
```

前進のみ。共有済みのファイルは書き換えない。

---

## 認可

```rust
// src/models/task.rs
pub struct TaskPolicy;

#[policy]
impl TaskPolicy {
    pub fn manage(user: &User, task: &Task) -> Access {
        if user.id == task.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()   // 403 ではなく 404
        }
    }
}

// ハンドラ
user.authorize(TaskPolicy::manage, &task).await?;
```

| やりたいこと | 書き方 |
| --- | --- |
| ログイン中のユーザー | 引数に `user: Authenticated<User>`(ゲストも来るなら `Auth<User>` → `auth.user().await?`) |
| ログイン必須 | `src/routes/web.rs` の `Authenticate` グループに入れる |
| 画面側でボタンを出し分け | `user.can(TaskPolicy::manage, &task).await?` の結果を props で渡す |

---

## 画面(Inertia + React)

```tsx
<Form action={`/tasks/${task.id}`} method="put">
    {({ errors, processing }) => (
        <>
            <TextField label="タイトル" name="title" defaultValue={task.title} error={errors.title} />
            <button disabled={processing}>保存</button>
        </>
    )}
</Form>
```

- フォームは `<Form>`、ボタン操作は `router.post / router.delete`(CSRF トークンとエラーの受け取りを自動で行う)。
- 画面遷移は `<Link href>`。一覧の操作では `preserveScroll` を付けるとスクロール位置が保たれる。
- props の型は `resources/js/types/models.ts`。全ページ共通の値は `src/http/middleware/handle_inertia_requests.rs` の `share` と `types/inertia.d.ts` の両方に足す。
- 1回だけ出すメッセージは `inertia::flash("toast", "...")?` → `AppLayout` が表示。
- `component("Tasks/Index")` のテストは、`pages/Tasks/Index.tsx` が存在するかまで確かめる。

---

## イベント・キュー・定期実行

```rust
// src/events/mod.rs — キューで動くリスナーがいるので Queueable も付ける
#[derive(Event, Queueable)]
pub struct TaskCompleted { pub task_id: u64, pub user_id: u64 }

// src/actions/tasks.rs — 発行側
TaskCompleted { task_id: task.id, user_id: task.user_id }.dispatch().await?;

// src/listeners/mod.rs — queued を付けるとキューに積まれ、queue コンテナが実行する
#[listener(queued)]
pub async fn record_task_completion(event: Event<TaskCompleted>) -> laravel::Result<()> { .. }

// src/console/mod.rs — 中身は actions に置き、ここには「いつ」だけ
schedule.call(actions::tasks::prune_completed).name("prune-completed-tasks").daily();
```

- 単独のジョブは `src/jobs/` に `#[derive(Queueable)]` + `#[job] impl` で書き、`.dispatch().await?`。
- イベントやジョブのフィールドはキューに保存されるので、借用ではなく ID などの所有した値を持たせる。
- 開発では `queue` コンテナ、本番では `queue` と `scheduler` コンテナが動く。

---

## テスト

見本:`tests/tasks.rs` `tests/task_completions.rs`

```rust
#[laravel::test]
async fn other_users_tasks_are_not_found(app: Application) -> laravel::Result<()> {
    let intruder = User::factory().create().await?;
    let task = Task::factory().create().await?;            // 別のユーザーのタスク

    app.delete(format!("/tasks/{}", task.id))
        .acting_as(&intruder)
        .await
        .assert_not_found();

    app.assert_model_exists(&task).await;
    Ok(())
}
```

| 道具 | 用途 |
| --- | --- |
| `Task::factory().completed().for_(Task::user, &user).create()` | 関連・状態つきのデータ |
| `.assert_inertia().component("Tasks/Index").equals("tasks.total", 1)` | 画面と props |
| `.from("/tasks?page=2")` → `.assert_redirect_to("/tasks?page=2")` | `Redirect::back()` の戻り先 |
| `.assert_redirect_back_with_errors(&["title"])` | 入力エラー |
| `let queue = queue::fake();` → `queue.assert_pushed_where::<Queued<record_task_completion>>(..)` | キューに積まれたか(実行はしない) |
| `app.listener(record_task_completion, TaskCompleted { .. })` | リスナーを直接実行 |
| `app.travel(16.minutes())` | 時計を進める |
| `actions::tasks::prune_completed().await?` | 定期実行の中身を直接呼ぶ |

エンドポイントごとに「未ログイン / 他人のデータ / 不正な入力 / 正常系」を押さえると、抜けが出にくくなります。

---

## AI コーディング支援

`AGENTS.md` と `.agents/skills/` は Laravel 公式が同梱している AI 向けの説明です(英語)。
Claude Code や Cursor はこれを読み、インストール済みの版のドキュメントを確認してから書きます。
このテンプレート固有の約束(日本語のメッセージ、`.env` に触れない等)は `AGENTS.md` の「This Template」にあります。
