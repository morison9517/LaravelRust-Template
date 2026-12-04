// タスクの完了(POST /tasks/{task}/completion)と、未完了に戻す(DELETE 同じURL)。
// 「完了」を1つのリソースとして扱うと、CRUD の動詞(store / destroy)だけで表せる。
use laravel::auth::Authenticated;
use laravel::prelude::*;

use crate::actions;
use crate::models::{Task, TaskPolicy, User};

pub async fn store(user: Authenticated<User>, task: Task) -> laravel::Result<Redirect> {
    user.authorize(TaskPolicy::manage, &task).await?;

    actions::tasks::complete(task).await?;

    Ok(Redirect::back())
}

pub async fn destroy(user: Authenticated<User>, task: Task) -> laravel::Result<Redirect> {
    user.authorize(TaskPolicy::manage, &task).await?;

    actions::tasks::reopen(task).await?;

    Ok(Redirect::back())
}
