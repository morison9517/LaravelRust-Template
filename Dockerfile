# =============================================================================
# アプリのイメージの作り方(多段ビルド)
#
#   上から順に実行される。Dockerは「前回と同じ工程は結果を再利用」するので、
#   変わりにくい作業(道具のインストール)を先に、よく変わる作業(コードのコピー)を後に書く。
#
#   ▼ このファイルにはステージが5つある
#       base   … Rustの共通の土台
#       dev    … 開発用(★開発中に使うのはこれだけ)
#       assets … 本番用に画面(React)を組み立てる工程
#       build  … 本番用にアプリを1個のファイルに固める工程
#       prod   … 本番用の完成品(上の2つの成果物だけを載せる)
#
#     compose.yml で target: dev と指定しているので、開発中は dev だけが作られる。
#     Vite の開発サーバーは Node の公式イメージをそのまま使っている(compose.yml の vite)。
# =============================================================================

# -----------------------------------------------------------------------------
# base = Rustの共通の土台
# -----------------------------------------------------------------------------
# ★Rustの版は 1.100.1 のように最後の番号まで書く(人によって版がずれないように)。
#   Cargo.toml の rust-version より新しければ動く。
FROM rust:1.100.1-bookworm AS base

WORKDIR /app

ENV TZ=Asia/Tokyo

# -----------------------------------------------------------------------------
# dev = 開発用ステージ(compose.yml の app と queue が使う)
#   ★コードはここではコンパイルしない。起動してからボリューム(compose.yml の volumes)に
#     ビルドするので、2回目以降は変わったところだけで済む。
# -----------------------------------------------------------------------------
FROM base AS dev

# watchexec = ファイルの保存を見張って、ビルドし直して再起動してくれる道具。版は固定する。
# rustfmt と clippy = 書き方を整える道具と、書き方の注意を出す道具(CI と同じチェックをコンテナの中でできるように)。
RUN rustup component add rustfmt clippy \
    && cargo install watchexec-cli --version 2.8.0 --locked \
    && rm -rf /usr/local/cargo/registry

COPY . .

CMD ["sh", "docker/dev/watch.sh", "web"]

# -----------------------------------------------------------------------------
# assets = 画面(React + Tailwind)を本番用に組み立てる
#   出来上がるのは public/build/ のCSSとJSだけ。Node は本番イメージには入らない。
# -----------------------------------------------------------------------------
FROM node:26-bookworm-slim AS assets

WORKDIR /app

COPY package.json package-lock.json ./
RUN npm ci --no-audit --no-fund

COPY vite.config.ts tsconfig.json ./
COPY resources ./resources
COPY public ./public
RUN npm run build

# -----------------------------------------------------------------------------
# build = アプリを1個の実行ファイルに固める(★初回は10分以上かかる)
#   マイグレーションも、このバイナリに埋め込まれる。
#   --mount=type=cache = 依存クレートとビルド結果を、次の build に持ち越すキャッシュ。
# -----------------------------------------------------------------------------
FROM base AS build

COPY . .

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/build \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked \
    && mkdir -p /out \
    && cp target/release/case_laravel-rust /out/app

# -----------------------------------------------------------------------------
# prod = 本番用の完成品(AWSに置くのはこれ)
#   実行ファイル1個 + 組み立て済みの画面 + HTMLの外枠 + 書き込み用の storage/ だけ。
#   Rust も Node も入っていない。
# -----------------------------------------------------------------------------
FROM debian:bookworm-slim AS prod

# ca-certificates … 外部サイトへHTTPSで通信するために必要
# tzdata          … 日本時間を扱うために必要(無いとUTCになる)
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates tzdata \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --uid 10001 --no-create-home --shell /usr/sbin/nologin app

ENV TZ=Asia/Tokyo \
    APP_ENV=production \
    APP_DEBUG=false \
    SERVER_HOST=0.0.0.0

WORKDIR /app

COPY --from=build /out/app ./app
COPY --from=assets /app/public ./public
# ★Rust版は画面の外枠(app.html)を実行時に読むので、一緒に載せる。
COPY resources/views ./resources/views
COPY --chown=app:app storage ./storage

# ★root ではなく専用ユーザーで動かす。万一乗っ取られても被害をコンテナ内の一部に留めるため。
USER app

EXPOSE 8002

CMD ["./app"]
