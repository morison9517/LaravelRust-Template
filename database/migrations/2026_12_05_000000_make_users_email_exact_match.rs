use laravel::db::AnyTransaction;

// MySQL 8.4 の既定の照合順序(utf8mb4_0900_ai_ci)は、アクセント・全角半角・大文字小文字の違いや
// ソフトハイフンを無視して比べる。すると "usér@" や全角の "ｕser@" で同じアカウントにログインでき、
// メールの書き方を変えるたびに試行制限(sessions.rs のメール×IP)が別のものとして数え直される。
// メールは登録時もログイン時も小文字にそろえているので、バイト単位の一致で比べる。
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("email").collation("utf8mb4_bin").change();
        })
        .await
}
