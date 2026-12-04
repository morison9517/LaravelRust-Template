use laravel::event::{Event, listener};

use crate::events::TaskCompleted;

// 完了の後処理をキュー(queue ワーカー)で行う見本。通知・集計・外部APIなど、
// リクエストを待たせたくない処理をここへ寄せる。今はログを1行出すだけ...
#[listener(queued)]
pub async fn record_task_completion(event: Event<TaskCompleted>) -> laravel::Result<()> {
    tracing::info!(task_id = event.task_id, user_id = event.user_id, "task completed");

    Ok(())
}
