use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tasks", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("title");
            table.text("notes").nullable();
            table.timestamp("completed_at").nullable();
            table.timestamps();

            // 一覧・件数・定期削除は、どれも「誰の」「完了か」で絞る...
            table.index(["user_id", "completed_at"]);
        })
        .await
}
