use laravel::event::Event;
use laravel::queue::Queueable;

// キューで動くリスナーがいるので Queueable も付ける(イベントごとキューに積まれる)。
#[derive(Event, Queueable)]
pub struct TaskCompleted {
    pub task_id: u64,
    pub user_id: u64,
}
