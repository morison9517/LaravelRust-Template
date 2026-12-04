# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands and the schedule (`mod.rs`).
- `src/actions/` — Reusable domain operations called from handlers, jobs, and the schedule.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — Rust migrations compiled into the binary; `database/seeders/` — seeders.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## This Template

- Everything runs in Docker (`compose.yml`: `db` MySQL 8.4, `app` server and `queue` worker rebuilt by watchexec via `docker/dev/watch.sh`, `vite` dev server). Run Cargo inside the container: `docker compose exec app cargo test`, `docker compose exec app cargo clippy --all-targets -- -D warnings`, `docker compose exec app cargo run -- route:list`. Frontend checks: `docker compose exec vite npm run check`.
- The database is MySQL (`database-mysql` feature, `DB_CONNECTION=mysql`). The `app` container runs `migrate --force` on every rebuild, so new migrations apply on save. Test databases are copies named `<DB_NAME>_1`, `<DB_NAME>_2`, … (granted by `docker/mysql/init/`).
- User-facing copy (pages, validation messages, error page) is Japanese. Add `.message("...")` in Japanese to every validation rule.
- Never read or edit `.env`; document new settings in `.env.example` (Japanese comments).
- `src/app.rs` refuses to start in production with the example `APP_KEY`; keep that guard.
- `src/http/middleware/csp.rs` (global) sends a nonce-based `Content-Security-Policy` on every response. An inline `<script>` in `resources/views/app.html` must carry `nonce="{{ csp_nonce() }}"`; tags emitted by `vite(...)`/`vite_react_refresh()` get it automatically.
- The task feature is the reference implementation: follow it for new resources (`src/models/task.rs` with scopes, `TaskPolicy::manage` returning `Access::deny_as_not_found()`, and `TaskFactory`; `src/http/handlers/tasks.rs` CRUD; `src/http/handlers/task_completions.rs` sub-resource instead of custom verbs; `src/actions/tasks.rs` for reusable domain operations; a `#[listener(queued)]` in `src/listeners/`; a named scheduled call in `src/console/mod.rs`; tests in `tests/tasks.rs`, `tests/task_completions.rs`, `tests/dashboard.rs`). Design rationale lives in `docs/ARCHITECTURE.md`.
- When a handler must authorize before validating (so other users' records return 404 regardless of input), take `request: Request` and call `request.validate::<T>()` after `user.authorize(..)`, as `tasks::update` does.
- CI (`.github/workflows/ci.yml`) runs `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run types:check`, `npm run check`, and `npm run build`; keep all of them green.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
