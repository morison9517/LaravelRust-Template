// 完了・未完了の切り替え、キューに積まれる後処理、定期削除を確かめるテスト。
use app::actions;
use app::events::TaskCompleted;
use app::listeners::record_task_completion;
use app::models::{Task, User};
use laravel::event::Queued;
use laravel::queue;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;

#[laravel::test]
async fn completing_a_task_queues_the_follow_up(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = Task::factory().for_(Task::user, &user).create().await?;
    let queue = queue::fake();

    app.post(format!("/tasks/{}/completion", task.id))
        .acting_as(&user)
        .from("/tasks?status=open&page=2")
        .await
        .assert_redirect_to("/tasks?status=open&page=2");

    app.assert_database_missing("tasks", json!({ "id": task.id, "completed_at": null }))
        .await;
    queue.assert_pushed_where::<Queued<record_task_completion>>(|job| job.task_id == task.id && job.user_id == user.id);

    Ok(())
}

#[laravel::test]
async fn completing_an_already_completed_task_does_nothing(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = Task::factory().completed().for_(Task::user, &user).create().await?;
    let queue = queue::fake();

    app.post(format!("/tasks/{}/completion", task.id))
        .acting_as(&user)
        .from("/tasks")
        .await
        .assert_redirect_to("/tasks");

    queue.assert_nothing_pushed();

    Ok(())
}

#[laravel::test]
async fn users_can_reopen_a_task(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = Task::factory().completed().for_(Task::user, &user).create().await?;

    app.delete(format!("/tasks/{}/completion", task.id))
        .acting_as(&user)
        .from("/tasks?status=completed")
        .await
        .assert_redirect_to("/tasks?status=completed");

    app.assert_database_has("tasks", json!({ "id": task.id, "completed_at": null }))
        .await;

    Ok(())
}

#[laravel::test]
async fn the_completion_listener_runs(app: Application) -> laravel::Result<()> {
    app.listener(record_task_completion, TaskCompleted { task_id: 1, user_id: 1 })
        .await
}

#[laravel::test]
async fn pruning_removes_only_old_completed_tasks(app: Application) -> laravel::Result<()> {
    let old = Task::factory().completed_ago(31.days()).create().await?;
    let recent = Task::factory().completed_ago(29.days()).create().await?;
    let open = Task::factory().create().await?;

    actions::tasks::prune_completed().await?;

    app.assert_model_missing(&old).await;
    app.assert_model_exists(&recent).await;
    app.assert_model_exists(&open).await;

    Ok(())
}
