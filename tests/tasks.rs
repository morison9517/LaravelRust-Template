// タスクの CRUD・絞り込み・ページ分け・他人のタスクの扱いを確かめるテスト。
use app::models::{Task, User};
use laravel::testing::prelude::*;

async fn task_of(user: &User) -> laravel::Result<Task> {
    Task::factory().for_(Task::user, user).create().await
}

#[laravel::test]
async fn guests_are_sent_to_login_from_tasks(app: Application) {
    app.get("/tasks").await.assert_redirect_to("/login");
    app.post("/tasks")
        .form([("title", "x")])
        .await
        .assert_redirect_to("/login");

    app.assert_database_count("tasks", 0).await;
}

#[laravel::test]
async fn the_task_list_shows_only_my_open_tasks_by_default(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let open = task_of(&user).await?;
    Task::factory().completed().for_(Task::user, &user).create().await?;
    Task::factory().create().await?;

    app.get("/tasks")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Tasks/Index")
        .equals("tasks.total", 1)
        .equals("tasks.data.0.id", open.id)
        .equals("filters.status", "open");

    Ok(())
}

#[laravel::test]
async fn the_task_list_can_be_filtered_by_status(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    task_of(&user).await?;
    let done = Task::factory().completed().for_(Task::user, &user).create().await?;

    app.get("/tasks?status=completed")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("tasks.total", 1)
        .equals("tasks.data.0.id", done.id);

    app.get("/tasks?status=all")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("tasks.total", 2);

    app.get("/tasks?status=bogus")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("filters.status", "open")
        .equals("tasks.total", 1);

    Ok(())
}

#[laravel::test]
async fn the_task_list_is_paginated_and_keeps_the_filter(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    Task::factory().count(12).for_(Task::user, &user).create().await?;

    app.get("/tasks")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("tasks.last_page", 2)
        .equals("tasks.to", 10);

    app.get("/tasks?status=all&page=2")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("tasks.current_page", 2)
        .equals("tasks.to", 12)
        .satisfies("tasks.prev_page_url", |url: String| url.contains("status=all"));

    Ok(())
}

#[laravel::test]
async fn users_can_create_a_task(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/tasks")
        .acting_as(&user)
        .form([("title", "  請求書を送る  "), ("notes", "")])
        .await
        .assert_redirect_to("/tasks");

    app.assert_database_has(
        "tasks",
        json!({ "user_id": user.id, "title": "請求書を送る", "notes": null, "completed_at": null }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn creating_a_task_validates_its_input(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let long_title = "あ".repeat(256);
    let long_notes = "あ".repeat(2001);

    for (form, field, message) in [
        (vec![("title", "")], "title", "タイトルを入力してください。"),
        (
            vec![("title", long_title.as_str())],
            "title",
            "タイトルは 255 文字までです。",
        ),
        (
            vec![("title", "ok"), ("notes", long_notes.as_str())],
            "notes",
            "メモは 2000 文字までです。",
        ),
    ] {
        app.post("/tasks")
            .acting_as(&user)
            .from("/tasks/create")
            .form(form)
            .await
            .assert_redirect_back_with_errors(&[field])
            .assert_invalid_messages(&[(field, message)]);
    }

    app.assert_database_count("tasks", 0).await;

    Ok(())
}

#[laravel::test]
async fn users_can_edit_and_update_their_task(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = task_of(&user).await?;
    let path = format!("/tasks/{}", task.id);

    app.get(format!("{path}/edit"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Tasks/Edit")
        .equals("task.id", task.id);

    app.put(&path)
        .acting_as(&user)
        .form([("title", "新しいタイトル"), ("notes", "メモ")])
        .await
        .assert_redirect_to("/tasks");

    app.assert_database_has(
        "tasks",
        json!({ "id": task.id, "title": "新しいタイトル", "notes": "メモ" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn users_can_delete_their_task(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let task = task_of(&user).await?;

    app.delete(format!("/tasks/{}", task.id))
        .acting_as(&user)
        .from("/tasks?page=2")
        .await
        .assert_redirect_to("/tasks?page=2");

    app.assert_model_missing(&task).await;

    Ok(())
}

#[laravel::test]
async fn other_users_tasks_are_not_found(app: Application) -> laravel::Result<()> {
    let intruder = User::factory().create().await?;
    let task = Task::factory().create().await?;
    let path = format!("/tasks/{}", task.id);

    app.get(format!("{path}/edit"))
        .acting_as(&intruder)
        .await
        .assert_not_found();
    // 入力が不正でも 404(検証より先に認可する)
    app.put(&path)
        .acting_as(&intruder)
        .form([("title", "")])
        .await
        .assert_not_found();
    app.put(&path)
        .acting_as(&intruder)
        .form([("title", "乗っ取り")])
        .await
        .assert_not_found();
    app.delete(&path).acting_as(&intruder).await.assert_not_found();
    app.post(format!("{path}/completion"))
        .acting_as(&intruder)
        .await
        .assert_not_found();

    app.assert_database_has(
        "tasks",
        json!({ "id": task.id, "title": task.title, "completed_at": null }),
    )
    .await;

    Ok(())
}
