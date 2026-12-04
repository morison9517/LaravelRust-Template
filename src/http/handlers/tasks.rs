// タスクの CRUD。ルートは src/routes/web.rs の resource!(tasks)。
// 「完了にする/戻す」は独自の動詞を足さず、別リソース(task_completions)に分けている。
use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::{Task, TaskPolicy, User};

const PER_PAGE: u64 = 10;

// 前後の空白は取り除かれ、空欄は None になってから届く(標準のミドルウェア)。
// fills = Task なので、ここに無い列(user_id・completed_at など)は送られてきても書き込まれない。
#[laravel::input(fills = Task)]
#[validate(authenticated)]
pub struct TaskInput {
    #[validate(
        required.message("タイトルを入力してください。"),
        max_length(255).message("タイトルは :max 文字までです。"),
    )]
    pub title: String,
    #[validate(max_length(2000).message("メモは :max 文字までです。"))]
    pub notes: Option<String>,
}

#[derive(Clone, Copy, Default, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    #[default]
    Open,
    Completed,
    All,
}

// 一覧の絞り込み。enum にしたので、不正な値(?status=bogus)は無視されて既定の Open に戻る。
#[laravel::query]
#[derive(Serialize)]
pub struct Filters {
    #[default]
    pub status: Status,
}

pub async fn index(user: Authenticated<User>, Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let status = match filters.status {
        Status::Open => Some(Task::is_open()),
        Status::Completed => Some(Task::is_completed()),
        Status::All => None,
    };

    let tasks = Task::query()
        .filter(Task::owned_by(&user))
        .filter(status)
        .latest(Task::created_at)
        .order_by(Task::id.desc())
        .paginate(PER_PAGE)
        .await?
        .on_each_side(1)
        .appends(&filters);

    Ok(inertia::render("Tasks/Index", props! { tasks, filters }))
}

pub async fn create() -> Page {
    inertia::render("Tasks/Create", props! {})
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<TaskInput>) -> laravel::Result<Redirect> {
    create!(Task {
        user_id: user.id,
        ..input
    })
    .await?;

    inertia::flash("toast", "タスクを追加しました。")?;

    Ok(redirect!(index))
}

pub async fn edit(user: Authenticated<User>, task: Task) -> laravel::Result<Page> {
    user.authorize(TaskPolicy::manage, &task).await?;

    Ok(inertia::render("Tasks/Edit", props! { task }))
}

// Valid<T> ではなく request.validate() を使い、認可 → 検証の順にする。
// 他人のタスクには、入力が正しくても間違っていても同じ 404 を返すため...
pub async fn update(user: Authenticated<User>, mut task: Task, request: Request) -> laravel::Result<Redirect> {
    user.authorize(TaskPolicy::manage, &task).await?;

    let input: TaskInput = request.validate().await?;
    update!(task { ..input }).await?;

    inertia::flash("toast", "タスクを更新しました。")?;

    Ok(redirect!(index))
}

pub async fn destroy(user: Authenticated<User>, task: Task) -> laravel::Result<Redirect> {
    user.authorize(TaskPolicy::manage, &task).await?;

    task.delete().await?;

    inertia::flash("toast", "タスクを削除しました。")?;

    Ok(Redirect::back())
}
