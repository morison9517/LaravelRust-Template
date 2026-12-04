#!/bin/sh
# =============================================================================
# 開発中の自動ビルド・自動再起動(compose.yml の app と queue が使う)
#
#   sh docker/dev/watch.sh web    … アプリ本体。起動のたびに未適用のマイグレーションを当ててからリクエストを受ける
#   sh docker/dev/watch.sh queue  … キューのワーカー
#
#   src/ や database/ を保存すると、ビルドし直して起動し直す。
#   ★ビルドに失敗したら、直して保存し直すまで止まったまま待つ(ログの赤い行を見る)。
#   ★--poll = ポーリング。Windows のフォルダはファイル変更の通知がコンテナに届かないため。
# =============================================================================
set -eu

BIN=./target/debug/case_laravel-rust

case "${1:-web}" in
    web) RUN="cargo build && $BIN migrate --force && exec $BIN" ;;
    queue) RUN="cargo build --quiet && exec $BIN queue:work" ;;
    *) echo "使い方: sh docker/dev/watch.sh web|queue" >&2; exit 1 ;;
esac

# --no-vcs-ignore = .gitignore に書いた .env も見張る(.env を直したら起動し直したいため)
# 最後の "$RUN" は、watchexec がシェル(sh)に渡して実行する。
exec watchexec \
    --poll 500ms \
    --debounce 300ms \
    --restart \
    --stop-signal SIGTERM \
    --no-vcs-ignore \
    --watch src \
    --watch database \
    --watch Cargo.toml \
    --watch Cargo.lock \
    --watch .env \
    -- "$RUN"
