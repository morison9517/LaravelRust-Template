// マイページ。ログイン必須は src/routes/web.rs の Authenticate グループで保証される。
use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use serde_json::json;

use crate::models::{Task, User};

const RECENT_LIMIT: u64 = 5;

#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> laravel::Result<Page> {
    let joined_at = user
        .created_at
        .in_tz("Asia/Tokyo")?
        .strftime("%Y年%-m月%-d日")
        .to_string();

    let open = Task::query()
        .filter(Task::owned_by(&user) & Task::is_open())
        .count()
        .await?;
    let completed = Task::query()
        .filter(Task::owned_by(&user) & Task::is_completed())
        .count()
        .await?;

    let recent_tasks = Task::query()
        .filter(Task::owned_by(&user) & Task::is_open())
        .latest(Task::created_at)
        .order_by(Task::id.desc())
        .limit(RECENT_LIMIT)
        .get()
        .await?;

    Ok(inertia::render(
        "Dashboard",
        props! {
            joinedAt => joined_at,
            stats => json!({ "open": open, "completed": completed }),
            recentTasks => recent_tasks,
        },
    ))
}
