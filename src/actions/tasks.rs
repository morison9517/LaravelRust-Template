use laravel::model::update;
use laravel::time::{Dates, Timestamp, ToSpan};

use crate::events::TaskCompleted;
use crate::models::Task;

/// 完了したタスクを残しておく日数。これより古いものは毎日の定期処理で消える。
pub const COMPLETED_RETENTION_DAYS: i64 = 30;

pub async fn complete(mut task: Task) -> laravel::Result<Task> {
    if task.completed_at.is_some() {
        return Ok(task);
    }

    update!(task {
        completed_at: laravel::now()
    })
    .await?;

    TaskCompleted {
        task_id: task.id,
        user_id: task.user_id,
    }
    .dispatch()
    .await?;

    Ok(task)
}

pub async fn reopen(mut task: Task) -> laravel::Result<Task> {
    update!(task {
        completed_at: None::<Timestamp>
    })
    .await?;

    Ok(task)
}

pub async fn prune_completed() -> laravel::Result<()> {
    let cutoff = laravel::now().minus(COMPLETED_RETENTION_DAYS.days());

    let deleted = Task::query().filter(Task::completed_at.lt(cutoff)).delete().await?;

    tracing::info!(deleted, "pruned completed tasks");

    Ok(())
}
