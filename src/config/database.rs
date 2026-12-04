// DBの接続先。中身は .env の DATABASE_URL(mysql://ユーザー:パスワード@ホスト:ポート/DB名)で決まる。
use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "mysql",
            ConnectionConfig::new("mysql://hack_user:hack_password@127.0.0.1:3312/hack_app"),
        )
        .apply_env(env);

    database
}
