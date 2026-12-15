# Session Pickup — teteloso

## Current Status
- **Active Branch:** `feat/secondary-screen-content`.
- **Phase:** Dashboard persistence and the Tarefas workflow are integrated. Agenda, Notificações, Relatórios, and Configurações now have routed content; cross-platform keyring smoke tests and desktop E2E coverage remain.

## Completed
- Defined repository AI structure (`prompts/`, `data/`, `agents/`, `evals/`, `infra/`, `PLANNING/`, `PICKUP.md`, `DEPENDENCIES.md`).
- Selected `infra/` as the standard automation/pipeline directory and **Inkscape CLI** for `.svg` vectorization of the flame-free cyclops genie mascot.
- Authored `prompts/system/teteloso-architect.md` and scoped task prompts `prompts/tasks/01-scaffold-dashboard-and-core.md` through `prompts/tasks/04-build-tasks-window-and-task-creation.md`.
- Adopted **GitHub Flow** and **Conventional Commits** (in English).
- Added and ran `infra/brand/vectorize-mascot.py`, producing synced transparent SVG assets for the flame-free mascot, flame-bearing mascot, and `teteloso` lockup with Inkscape CLI and FFmpeg.
- Added and passed `evals/tests/test_brand_svg.py` for all processed/public brand SVGs; recorded results in `evals/scorecards/2026-11-30-brand-svg-vectorization.md`.
- Added Rust domain entities/value objects, application repository/health ports and dashboard metrics use case, SQLCipher-backed database bootstrap, schema migration `v1`, and a thin Tauri system-health command.
- Added the Next.js/TypeScript Clean Architecture scaffold, DTOs, in-memory browser gateway, Tauri gateway adapter, and responsive `pt-BR` dashboard using the existing `/assets/brand/brand-lockup-teteloso.svg` asset.
- Added starter Rust unit tests and Vitest tests for in-memory gateway behavior.
- Added Task 03 prompt and connected Tauri dashboard reads, system health, and mark-all-read to SQLite repositories and application use cases.
- Added OS keyring-backed SQLCipher key provisioning with secure random generation and startup-buffer zeroization; browser mode continues to use the in-memory gateway.
- Added tests for aggregation, empty dashboards, SQLite reads/writes, health/backup telemetry, key provisioning failures/reuse, encrypted database re-opening, and localized date labels. Historical chart data remains explicitly illustrative because schema v1 has no task history.
- Added Task 04 prompt, shared app shell navigation, a responsive `/tarefas` screen, task creation and progress updates, and persisted task-created notifications. Task/notification writes are transactional and require no schema migration.
- Added Rust and Vitest coverage for task validation/status rules, CRUD persistence, atomic rollback, dashboard contract mapping, browser gateway state sharing, and dashboard metrics updates.
- Added the Agenda, Notificações, Relatórios, and Configurações reference PNGs and implemented responsive routed screens using task deadlines, persisted notifications, current dashboard metrics, and device-local preferences.

## Immediate Next Steps
1. Smoke-test OS credential-store access and desktop startup on each supported platform; fail closed if its secure credential store is unavailable.
2. Add desktop E2E coverage for task creation, progress completion, dashboard refresh, task-created notifications, and persistence after restart.
3. Add task history storage before implementing live performance charts and KPI trend lines.
4. Verify desktop packaging and release readiness after platform smoke tests.
5. Add native event storage/reminders and connect startup/tray preferences when those desktop capabilities are implemented.
