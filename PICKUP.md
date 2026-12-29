# Session Pickup — teteloso

## Current Status
- **Active Branch:** `fix/isolate-debug-database-and-keyring` (branched off `main` after PR #6 merged Task datetime picker fix).
- **Phase:** Isolated debug builds (`cargo tauri dev`) from production user data and OS Keychain credentials (`app_data_dir/dev/teteloso-dev.sqlite3` + `com.teteloso.desktop.dev`), with fail-closed symlink and collision guards while keeping release builds (`teteloso.sqlite3` + `com.teteloso.desktop`) unchanged. Ready to push and merge into `main`, then proceed with PR 2 (macOS squircle icon, rich notifications, and menu-bar tray/background mode).

## Completed
- Defined repository AI structure (`prompts/`, `data/`, `agents/`, `evals/`, `infra/`, `PLANNING/`, `PICKUP.md`, `DEPENDENCIES.md`).
- Selected `infra/` as the standard automation/pipeline directory and **Inkscape CLI** for `.svg` vectorization of the flame-free cyclops genie mascot.
- Authored `prompts/system/teteloso-architect.md` and scoped task prompts `prompts/tasks/01-scaffold-dashboard-and-core.md` through `prompts/tasks/05-match-reference-screens-and-simulate-daily-use.md`.
- Adopted **GitHub Flow** and **Conventional Commits** (in English).
- Added and ran `infra/brand/vectorize-mascot.py`, producing synced transparent SVG assets for the flame-free mascot, flame-bearing mascot, and `teteloso` lockup with Inkscape CLI and FFmpeg.
- Added and passed `evals/tests/test_brand_svg.py` for all processed/public brand SVGs; recorded results in `evals/scorecards/2026-11-30-brand-svg-vectorization.md`.
- Added Rust domain entities/value objects, application repository/health ports and dashboard metrics use case, SQLCipher-backed database bootstrap, schema migration `v1`, and a thin Tauri system-health command.
- Added the Next.js/TypeScript Clean Architecture scaffold, DTOs, in-memory browser gateway, Tauri gateway adapter, and responsive `pt-BR` dashboard using the existing `/assets/brand/brand-lockup-teteloso.svg` asset.
- Added starter Rust unit tests and Vitest tests for in-memory gateway behavior.
- Added Task 03 prompt and connected Tauri dashboard reads, system health, and mark-all-read to SQLite repositories and application use cases.
- Added OS keyring-backed SQLCipher key provisioning with secure random generation and startup-buffer zeroization; browser mode continues to use the in-memory gateway.
- Added tests for aggregation, empty dashboards, SQLite reads/writes, health/backup telemetry, key provisioning failures/reuse, encrypted database re-opening, and localized date labels. Task-history storage and event/task aggregates are now versioned and test-covered.
- Added Task 04 prompt, shared app shell navigation, a responsive `/tarefas` screen, task creation and progress updates, and persisted task-created notifications. Task/notification writes are transactional and require no schema migration.
- Added Rust and Vitest coverage for task validation/status rules, CRUD persistence, atomic rollback, dashboard contract mapping, browser gateway state sharing, and dashboard metrics updates.
- Added `/agenda`, `/notificacoes`, `/relatorios`, and `/configuracoes`, and updated `/tarefas` to follow the reference panel structure. Priorities, tags, calendar events, notification categories, and task-history points use encrypted SQLite migrations v2–v3. Runtime assets are synchronized into Next's `src/public` directory.
- Added an explicit debug-only `task5-*` encrypted test profile, deterministic 42-task/15-event/8-notification fixture set, fixed-clock multi-day encrypted database tests, and Playwright reference screenshots/workflows. Normal desktop startup remains unseeded.
- Captured desktop startup with a seeded, isolated `task5-final` profile and verified its encrypted contents via the opt-in profile verifier.
- Conducted a read-only security and architecture review and authored scoped task prompts `prompts/tasks/06-security-hardening-dev-isolation-and-webview.md`, `prompts/tasks/07-data-safety-migrations-backups-and-ci.md`, and `prompts/tasks/08-architecture-concurrency-contracts-and-cleanup.md` (merged into `main` via PR #1).
- Audited all six rendered screen captures (`evals/traces/task-5/captures/*.png`) directly against `data/raw/ui/*.png` and authored `prompts/tasks/09-refine-ui-visual-fidelity-to-references.md` (merged into `main` via PR #2).
- Completed Task 09 across all six screens (`AppShell`, `Dashboard`, `Tarefas`, `Agenda`, `Notificações`, `Relatórios`, `Configurações`), bundling `@fontsource/inter`, aligning layout grids/typography/CTAs/iconography/`DD/MM` dates, fixing an Agenda `Dia`-view crash and mobile overflow on `/relatorios`, and recording captures and scorecard under `evals/traces/task-9/` and `evals/scorecards/2026-12-25-task-9-ui-reference-fidelity.md` (merged into `main` via PR #3).
- Replaced `window.confirm` with an in-app `ConfirmDialog` across Tarefas, Agenda, and Notificações so deletions work reliably in Tauri macOS WKWebView, added WebKit-safe local datetime utilities (`src/domain/date-time.ts`), aligned Agenda hour gridlines with dynamic bounds and default event slots, preserved exact task due times, and normalized Rust domain/DTO timestamps and clock injection (merged into `main` via PR #4).
- Added end-to-end desktop notifications and native OS reminders (`tauri-plugin-notification`), migration `v4` (`delivered_reminders` and `app_preferences`), `EvaluateDueNotifications` background scheduler (30s interval) for overdue tasks, due-soon tasks (≤30 min), and calendar event reminders with reschedule-aware deduplication, completion/event-creation notifications, live `notifications-updated` event subscription, numeric timestamp sorting in `/notificacoes`, and Settings → Notificações toggle + test notification button (merged into `main` via PR #5).
- Replaced `<input type="datetime-local">` across `TaskCreatePanel`, `CreateTaskDialog`, and `CalendarEventDialog` with a synchronized `DateTimeFields` (`type="date"` + `type="time"`) component and `mergeDateAndTime`/`splitDateTimeLocal` helpers, eliminating WebKit/WKWebView `badInput` validation failures when editing only the time without manually re-selecting the date (merged into `main` via PR #6).
- Isolated debug builds (`cargo tauri dev`) into `app_data_dir/dev/teteloso-dev.sqlite3` with dedicated OS keyring service `com.teteloso.desktop.dev` (`DevDatabaseKeyProvider`), adding fail-closed symlink/collision guards and unit tests while keeping release builds bound to `teteloso.sqlite3` and `com.teteloso.desktop` (Task 06 item S1).

## Immediate Next Steps
1. Push `fix/isolate-debug-database-and-keyring` and merge PR into `main`.
2. Execute PR 2: macOS dark navy squircle `.icns` icon, richer notification titles/bodies, and Menu Bar tray icon with "Minimizar para a bandeja" background mode.
2. Execute `Task 06` (Wave 1: dev/prod isolation, loopback dev server, CSP, capabilities/command allowlist/navigation guard, key zeroization, error sanitization, Unix file permissions, and `localStorage` validation).
3. Execute `Task 07` (Wave 2: schema downgrade guard, migration `v4` constraints, encrypted backup/recovery, threat-model ADR, and GitHub Actions CI with dependency auditing).
4. Execute `Task 08` (Wave 3: async DB execution, cached integrity checks, clean boundaries, split endpoints, UTC timestamps + dynamic overdue, event domain errors, and single-source SVG assets).
5. Smoke-test OS credential-store access, release signing/notarization, and desktop packaging on target platforms.
