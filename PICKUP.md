# Session Pickup — teteloso

## Current Status
- **Active Branch:** `feat/reference-accuracy-and-test-simulation`.
- **Phase:** All reference screen routes now use persisted, versioned task/event/history data. Task 5 adds an isolated encrypted desktop simulation profile and repeatable 1536×1024 Playwright screenshot/workflow tests; platform keyring smoke tests and packaging checks remain.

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

## Immediate Next Steps
1. Smoke-test OS credential-store access and desktop startup on each supported platform; fail closed if its secure credential store is unavailable.
2. Run platform keychain smoke tests and desktop E2E on supported target operating systems.
3. Add persisted focus sessions and scheduled OS reminders before displaying those reference-specific behaviors as available.
4. Verify desktop packaging and release readiness after platform smoke tests.
