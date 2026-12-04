// マイページの件数と「最近の未完了タスク」を確かめるテスト。
use app::models::{Task, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_dashboard_shows_my_task_stats(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    Task::factory().count(7).for_(Task::user, &user).create().await?;
    Task::factory()
        .completed()
        .count(2)
        .for_(Task::user, &user)
        .create()
        .await?;
    Task::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .equals("stats.open", 7)
        .equals("stats.completed", 2)
        .has_count("recentTasks", 5);

    Ok(())
}
