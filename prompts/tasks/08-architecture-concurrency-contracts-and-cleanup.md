# Task 08: Architecture Refactor — Concurrency, Clean Boundaries, Time Integrity, and Asset Hygiene

## Objective

Address the architectural, scalability, and maintainability issues identified during the system review without breaking existing screens, encrypted persistence, or test coverage.

This task delivers Wave 3: moving database work off the Tauri main thread, caching database integrity checks, tightening Clean Architecture boundaries, splitting the monolithic dashboard query, preventing silent in-memory fallback in production, standardizing timestamps to UTC with dynamic overdue derivation, separating domain error types, and eliminating duplicated brand assets.

## Read Before Coding

Read and follow:

- `AGENTS.md`
- `prompts/system/teteloso-architect.md`
- `PICKUP.md`
- `PLANNING/PLAN.md`
- `PLANNING/BACKLOG.md`
- `DEPENDENCIES.md`
- `prompts/tasks/06-security-hardening-dev-isolation-and-webview.md`
- `prompts/tasks/07-data-safety-migrations-backups-and-ci.md`
- `src-tauri/src/lib.rs`
- `src-tauri/src/interfaces/state.rs`
- `src-tauri/src/interfaces/commands.rs`
- `src-tauri/src/interfaces/dto.rs`
- `src-tauri/src/domain/`
- `src-tauri/src/application/`
- `src-tauri/src/infrastructure/persistence/repositories.rs`
- `src/domain/dashboard-dto.ts`
- `src/application/ports/dashboard-gateway.ts`
- `src/infrastructure/dashboard-gateway-factory.ts`
- `src/infrastructure/tauri-dashboard-gateway.ts`
- `src/infrastructure/in-memory-dashboard-gateway.ts`
- `src/presentation/components/`
- `infra/brand/vectorize-mascot.py`
- `evals/tests/test_brand_svg.py`

Run after Tasks 06 and 07 so CI, schema downgrade protection, and IPC error sanitization are already in place. Preserve unrelated local changes.

## Current State

- **A1 (Synchronous commands on the main thread):** 15 of the 17 `#[tauri::command]` handlers in `src-tauri/src/interfaces/commands.rs` remain synchronous `fn` functions sharing a single `Arc<Mutex<Connection>>` (only `send_test_notification` and `sync_due_notifications` are currently `async fn`). Slow queries or lock contention freeze the UI thread.
- **A2 (`PRAGMA quick_check` on every dashboard fetch):** `SqliteSystemHealthProvider::get_health` runs `PRAGMA quick_check` on every `get_dashboard` invocation, scaling `O(database size)` on every UI refresh.
- **A3 (`get_dashboard` god-endpoint):** Every screen reloads the entire task list, calendar event list, notification list, and history aggregates in a single IPC payload.
- **A4 (Mutex poisoning):** `std::sync::Mutex<Connection>` permanently poisons if any thread panics while holding the lock, rendering the app unusable until restart.
- **A5 (Layer boundary leaks):** `AppState.connection` is `pub`, command handlers instantiate SQLite repositories on every call, and domain structs (`Task`, `CalendarEvent`, `Notification`) derive `serde::Serialize`/`Deserialize`.
- **A6 (Silent fallback to in-memory gateway):** `src/infrastructure/dashboard-gateway-factory.ts` silently falls back to `InMemoryDashboardGateway` whenever `window.__TAURI_INTERNALS__` is absent, risking unpersisted edits if runtime detection fails.
- **A7 (Timezone-naive timestamps):** `AppState::now` uses `Local::now().naive_local()` and stores local naive timestamps as `TEXT`, creating ambiguity across DST transitions and timezone changes.
- **A8 (Persisted derived `overdue` status):** `overdue` is stored in SQLite and can become stale between writes as time advances.
- **A9 (Reused domain error variants):** `CalendarEvent::create` returns `DomainError::InvalidTaskTitle`, `InvalidTaskCategory`, and `InvalidTaskDescription`.
- **A11 & A12 (Docs drift and duplicated SVG assets):** Brand SVGs are committed in three directories (`data/processed/brand/`, `public/assets/brand/`, `src/public/assets/brand/`), and `PICKUP.md` can drift behind `main`.

## Scope

### 1. Move database work off the main thread and harden concurrency (A1, A2, A4)

- Convert Tauri IPC commands in `src-tauri/src/interfaces/commands.rs` to `async fn` and offload blocking SQLCipher operations via `tauri::async_runtime::spawn_blocking` (or a dedicated single-owner DB worker thread communicating over channels, which also eliminates mutex poisoning completely).
- If a mutex remains in use, replace `std::sync::Mutex` with `parking_lot::Mutex` or handle poison recovery explicitly and safely without silently continuing on corrupted transaction state.
- Run `PRAGMA quick_check` once at startup (and optionally on an explicit health-check command or timed cache, e.g., TTL ≥ 5 minutes), caching the result in `AppState` instead of executing it on every `get_dashboard` call.

### 2. Enforce Clean Architecture boundaries in Rust (A5)

- Make `AppState` fields private (`connection` / DB handle not `pub`) and expose application-service or repository factories/handles constructed once at startup.
- Keep `src-tauri/src/interfaces/commands.rs` strictly as thin async adapters mapping DTOs to application use cases.
- Remove `serde::Serialize` and `serde::Deserialize` derives from `src-tauri/src/domain/` entities and value objects (`task.rs`, `calendar_event.rs`, `notification.rs`, `value_objects.rs`), keeping all wire serialization inside `src-tauri/src/interfaces/dto.rs`.

### 3. Split the monolithic `get_dashboard` query into focused endpoints (A3)

- Design focused application use cases and Tauri commands aligned with each screen (update `src-tauri/build.rs` command manifest and `src-tauri/capabilities/main.json` accordingly):
  - Dashboard summary & KPIs (`get_dashboard_summary` or scoped `get_dashboard`).
  - Paginated/filterable tasks (`list_tasks` with status/category/search/limit/offset).
  - Date-range calendar events (`list_calendar_events` with `from`/`to` range).
  - Paginated/filterable notifications (`list_notifications` with read/category filter).
  - Reports history (`get_reports_summary` with date window).
- Update `DashboardGateway` (or split into focused gateway interfaces), `TauriDashboardGateway`, and `InMemoryDashboardGateway` in sync so browser mode and E2E tests stay fully functional.
- Preserve existing visual layout and interactions across all six screens.

### 4. Eliminate silent fallback to in-memory storage (A6)

- Keep `InMemoryDashboardGateway` available for browser-based UI development and Vitest/Playwright testing, **only** when explicitly running in browser/demo mode.
- When running outside Tauri in a non-test environment, render an unmistakable, non-blocking `pt-BR` banner (e.g., *"Modo demonstração — alterações não são salvas localmente"*) in `AppShell`, and in desktop production builds fail explicitly with a clear `pt-BR` error if the Tauri IPC bridge fails to initialize instead of silently switching to mock data.

### 5. Standardize timestamps to UTC and derive `overdue` dynamically (A7, A8)

- Persist all timestamps (`due_at`, `starts_at`, `ends_at`, `created_at`, `updated_at`, `recorded_at`, `completed_at`) in UTC RFC 3339 format (`YYYY-MM-DDTHH:MM:SSZ`) using `chrono::DateTime<Utc>` in domain and application layers; convert to user local time only in presentation/DTO formatting.
- Provide a safe, idempotent migration (`v6`, following Task 07's `v5` `CHECK` constraints) or backward-compatible parser so existing local naive timestamps already stored in encrypted databases are handled cleanly without data loss.
- Compute `TaskStatus::Overdue` dynamically on read using `(progress < 100, due_at < now)` rather than relying on a stale persisted `'overdue'` status value (keep persistence backward-compatible with existing schema rows while normalizing writes to non-derived states or syncing consistently).
- Preserve deterministic injected test clocks (`TETELOSO_TEST_CLOCK` / fixed clock in tests) using `DateTime<Utc>` / explicit offset parsing.
- Evaluate migrating from `chrono` (unmaintained per `RUSTSEC-2026-0543`) to `jiff` during this UTC refactor so the temporary `RUSTSEC-2026-0543` ignore in `src-tauri/deny.toml` can be removed.

### 6. Introduce aggregate-specific domain errors (A9)

- Update `src-tauri/src/domain/value_objects.rs` and `calendar_event.rs` so `CalendarEvent` validation returns event-specific error variants (e.g., `InvalidEventTitle`, `InvalidEventCategory`, `InvalidEventDescription`, `InvalidEventSchedule`) instead of reusing `InvalidTask*` errors.
- Map each variant to an accurate `pt-BR` message in `src-tauri/src/interfaces/dto.rs`.

### 7. Consolidate duplicated brand assets and sync planning docs (A11, A12)

- Establish a single committed source of truth for generated runtime SVGs (e.g., `data/processed/brand/` or `public/assets/brand/`), and sync runtime copies into `src/public/assets/brand/` via a deterministic build/predev step (e.g., `npm run sync:assets` wired into `predev`/`prebuild` and documented in `infra/brand/`).
- Update `evals/tests/test_brand_svg.py` and `.gitignore` accordingly so duplicated copies cannot silently drift.
- Ensure `PICKUP.md`, `PLANNING/PLAN.md`, and `PLANNING/BACKLOG.md` accurately reflect the active branch and completed work.

## Tests and Verification

Add or update tests across every refactored layer:

- **Rust unit & integration tests:**
  - Concurrency: verify multiple concurrent async command invocations execute safely without deadlocking or blocking the executor.
  - Health caching: verify `get_health` returns cached integrity state without running `PRAGMA quick_check` on every call (test via counter or spy/instrumentation).
  - Domain purity: confirm `src-tauri/src/domain/` compiles with zero `serde` usage and `CalendarEvent` emits event-specific `DomainError` variants.
  - UTC & dynamic `overdue`: verify tasks transition to `overdue` automatically when the injected UTC clock advances past `due_at` without requiring a write, and handle DST/offset inputs deterministically.
  - Paginated/range repository queries: verify task filters/pagination, calendar date-range queries, and notification filters on encrypted SQLite.
  - Legacy timestamp compatibility: verify existing databases containing naive local timestamps migrate/read cleanly.
- **Frontend (Vitest & Playwright) tests:**
  - Gateway contract tests for the split endpoints in `InMemoryDashboardGateway` and `TauriDashboardGateway`.
  - Verify demo-mode banner renders when running in browser fallback mode and is absent when Tauri runtime is active.
  - Verify all six routes (`/`, `/tarefas`, `/agenda`, `/notificacoes`, `/relatorios`, `/configuracoes`) remain visually and functionally intact at 1536×1024.
- **Asset pipeline check:**
  - Verify `npm run sync:assets` + `python3 -m unittest evals.tests.test_brand_svg` succeed cleanly.

Run and report the exact output of:

- `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`
- `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`
- `cargo test --manifest-path src-tauri/Cargo.toml`
- `npm run typecheck` from `src/`
- `npm test` from `src/`
- `npm run build` from `src/`
- `npm run test:e2e` from `src/`
- `python3 -m unittest evals.tests.test_brand_svg`

## Completion Criteria

- All Tauri commands execute asynchronously off the UI thread with no unrecovered mutex poisoning risk.
- `PRAGMA quick_check` is cached rather than executed on every dashboard read.
- `AppState` encapsulates persistence internals, and `src-tauri/src/domain/` has zero `serde` dependencies.
- Screens query focused, scalable endpoints instead of fetching the entire database on every navigation.
- Non-Tauri browser fallback displays an explicit `pt-BR` demo banner and never fails silently in desktop builds.
- Timestamps are persisted in UTC RFC 3339, `overdue` is derived dynamically at read time, and existing encrypted databases upgrade cleanly.
- `CalendarEvent` uses event-specific domain error variants with accurate `pt-BR` UI messages.
- Brand SVG assets have a single source of truth synced automatically at build time.
- All automated checks (Rust, Vitest, Next.js build, Playwright E2E, and brand SVG evals) pass.

## Non-Goals, Stop Conditions & Git Authority

- **Non-Goals:** Do not alter existing migrations `v1`–`v5`, weaken WebView CSP/capabilities from `Task 06`, or redesign screen layouts.
- **Stop Conditions:** Stop and report if `Task 06` (capabilities/command manifest) or `Task 07` (`v5` schema constraints + downgrade guard) has not yet merged onto the base branch, as this task depends on both.
- **Git Authority:** Do not commit or push unless explicitly requested.

## Completion Report

Report concurrency architecture chosen, split IPC command contracts, timestamp migration details, asset sync mechanism, all commands/tests executed and their results (marking any unrun check `UNVERIFIED`), and any remaining follow-ups. Record verification results in `evals/scorecards/` using `evals/scorecards/scorecard-template.md` and update `PICKUP.md`, `PLANNING/PLAN.md`, and `PLANNING/BACKLOG.md`.
