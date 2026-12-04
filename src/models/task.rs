use laravel::auth::{Access, policy};
use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::{Dates, Span, Timestamp, ToSpan};

use crate::models::User;

#[model]
pub struct Task {
    pub id: u64,
    pub user_id: u64,
    pub title: String,
    pub notes: Option<String>,
    pub completed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl Task {
    pub fn owned_by(user: &User) -> Condition {
        Task::user_id.eq(user.id)
    }

    pub fn is_open() -> Condition {
        Task::completed_at.is_null()
    }

    pub fn is_completed() -> Condition {
        Task::completed_at.is_not_null()
    }
}

pub struct TaskPolicy;

#[policy]
impl TaskPolicy {
    // 403 ではなく 404 にする。他人のタスクが「存在する」ことすら見せないため...
    pub fn manage(user: &User, task: &Task) -> Access {
        if user.id == task.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(Task)]
pub struct TaskFactory;

impl TaskFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Task> {
        create!(Task {
            user: User::factory(),
            title: *fake.pick(&[
                "企画書のたたき台を作る",
                "週次ミーティングの議題をまとめる",
                "請求書を送る",
                "本番のバックアップを確認する",
                "レビュー依頼に返信する",
                "依存パッケージを更新する",
                "問い合わせに回答する",
                "README を見直す",
                "負荷試験の結果をまとめる",
                "新メンバーの環境構築を手伝う",
            ]),
        })
    }

    pub fn completed(self) -> Self {
        self.state(|task, fake| task.completed_at(fake.past(7.days())))
    }

    pub fn completed_ago(self, age: Span) -> Self {
        self.state(move |task, _| task.completed_at(laravel::now().minus(age)))
    }
}
