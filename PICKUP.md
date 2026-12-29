# Session Pickup — teteloso

## Current Status
- **Active Branch:** `refactor/architecture-concurrency-utc-and-assets` (branched off `main` at `41a5198` after PR #29 merged `Task 07`).
- **Phase:** Completed Wave 3 (`Task 08`: async DB concurrency, cached `PRAGMA quick_check`, pure `domain/`/`application/` boundaries, split screen endpoints, browser demo banner, UTC RFC 3339 migration `v6` + `chrono` → `jiff`, event-specific domain errors, single-source brand SVGs, and `ADR 0010`). Ready for PR merge; next milestone is pre-`v0.1.0` platform checks and release packaging.

## Recently Completed
- **Task 08 (`refactor/architecture-concurrency-utc-and-assets`):** Converted all 24 Tauri commands to async (`spawn_blocking` + `parking_lot::Mutex`), cached `PRAGMA quick_check` (5-min TTL), encapsulated `AppState` and removed all `serde` from `domain/` and `application/`, added `list_tasks`/`list_calendar_events`/`list_notifications`/`get_reports_summary`, added `Modo demonstração` banner in `AppShell`, migrated to UTC RFC 3339 (`v6`) with dynamic `overdue` derivation and `jiff` (clearing `src-tauri/deny.toml` to `ignore = []`), added event-specific `DomainError` variants, consolidated brand SVGs to single-source `public/assets/brand/` with `predev`/`prebuild` sync, authored `PLANNING/adr/0010-async-db-utc-jiff-and-single-source-assets.md`, and recorded `evals/scorecards/2026-12-29-task-8-architecture-refactor.md`.
- **PR #29 (`feat/data-safety-migrations-backups-and-lint` — Task 07):** Shipped schema downgrade protection, encrypted pre-migration snapshots, `v5` `CHECK` constraints, real encrypted backups + Settings UI, `ADR 0009`, and Biome frontend linting in CI.
- *(For earlier milestone history through PR #27, see `PLANNING/CHANGELOG.md`.)*

## Open Risks & Active Debt
- **Release readiness (Pre-`v0.1.0`):** Linux and Windows OS keyring smoke tests, macOS Developer ID signing + Hardened Runtime + Apple Notarization, and an interactive in-app backup restore wizard remain pending before tagging `v0.1.0`.
- **Future product features:** Focus-session tracking (`Relatórios → Tempo`) and OS launch-at-login (`Iniciar com o sistema`) remain intentionally disabled until implemented.
- **Repository media footprint:** Historical Playwright visual-audit PNG traces (`evals/traces/task-5/`, `task-9/`, ~14 MB) remain committed for reference comparison; consider moving future visual captures to CI artifacts or Git LFS.

## Immediate Next Steps
1. Review, commit/push, and merge `refactor/architecture-concurrency-utc-and-assets` into `main` via PR (verifying `cargo-deny` passes with `ignore = []`).
2. Smoke-test `cargo tauri dev` and `cargo tauri build` against an existing encrypted database to verify seamless `v5` → `v6` upgrade + encrypted pre-migration snapshot creation.
3. Run Linux/Windows OS keyring smoke tests, configure Developer ID macOS signing/notarization, and tag `v0.1.0`.
