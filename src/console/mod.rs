mod inspire;

use laravel::schedule::{self, Schedule};

use crate::actions;

// 本番では scheduler コンテナが毎分これを見て、時刻が来たものを実行する(compose.prod.yml)。
// 中身は actions に置き、ここには「いつ動かすか」だけを書く(テストは action を直接呼ぶ)。
#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .call(actions::tasks::prune_completed)
        .name("prune-completed-tasks")
        .daily();
}
