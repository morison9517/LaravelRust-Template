use laravel::db::seeder;
use laravel::model::{Faker, create};

use crate::models::{Task, User};

// 手元で画面を触るためのデータ。test@example.com / password でログインできる。
// 乱数の種を固定しているので、何度作り直しても同じ内容になる...
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    Faker::seed(42);

    let user = create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    Task::factory().count(18).for_(Task::user, &user).create().await?;

    Task::factory()
        .completed()
        .count(6)
        .for_(Task::user, &user)
        .create()
        .await?;

    Ok(())
}
