# Session Pickup — teteloso

## Current Status
- **Active Branch:** `fix/bounded-scrollable-panels` (branched off `main` at `8dbaf55` after PR #30 merged `Task 08` and PR #31 merged the macOS Dock icon fix).
- **Phase:** Post-Wave 3 UI polish complete (`fix/bounded-scrollable-panels`: bounded scrollable containers across all six screens, sticky desktop sidebar, theme-aware scrollbars, and Playwright E2E regression test). Ready for PR merge; next milestone is pre-`v0.1.0` platform checks and release packaging.

## Recently Completed
- **`fix/bounded-scrollable-panels`:** Bounded dynamic list containers across `/tarefas`, `/notificacoes`, Dashboard, `/agenda`, `/relatorios`, and `/configuracoes` with internal scrolling, pinned `.sidebar` to desktop viewport height, added dark/light custom scrollbars, kept the 5-item Dashboard previews intact, and verified with Biome lint, `tsc --noEmit`, `30/30` Vitest unit tests, `next build`, and `15/15` Playwright E2E tests (including a `1440×960` overflow regression test).
- **PR #31 (`fix/macos-dock-tile-icon`):** Rendered transparent macOS Dock and `Cmd+Tab` icons via `NSDockTile` `contentView` and amended `ADR 0006`.
- **PR #30 (`refactor/architecture-concurrency-utc-and-assets` — Task 08):** Converted all 24 Tauri commands to async (`spawn_blocking` + `parking_lot::Mutex`), cached `PRAGMA quick_check` (5-min TTL), encapsulated `AppState` and removed all `serde` from `domain/` and `application/`, added split screen endpoints (`list_tasks`, `list_calendar_events`, `list_notifications`, `get_reports_summary`), added `Modo demonstração` banner in `AppShell`, migrated to UTC RFC 3339 (`v6`) with dynamic `overdue` derivation and `jiff` (`src-tauri/deny.toml` `ignore = []`), added event-specific `DomainError` variants, consolidated brand SVGs to `public/assets/brand/`, authored `ADR 0010`, and recorded `evals/scorecards/2026-12-29-task-8-architecture-refactor.md`.
- *(For earlier milestone history through PR #29, see `PLANNING/CHANGELOG.md`.)*

## Open Risks & Active Debt
- **Release readiness (Pre-`v0.1.0`):** Linux and Windows OS keyring smoke tests, macOS Developer ID signing + Hardened Runtime + Apple Notarization, and an interactive in-app backup restore wizard remain pending before tagging `v0.1.0`.
- **Future product features:** Focus-session tracking (`Relatórios → Tempo`) and OS launch-at-login (`Iniciar com o sistema`) remain intentionally disabled until implemented.
- **Repository media footprint:** Historical Playwright visual-audit PNG traces (`evals/traces/task-5/`, `task-9/`, ~14 MB) remain committed for reference comparison; consider moving future visual captures to CI artifacts or Git LFS.

## Immediate Next Steps
1. Smoke-test `fix/bounded-scrollable-panels` in `cargo tauri dev` (dark & light themes) and merge into `main` via PR.
2. Smoke-test `cargo tauri dev` and `cargo tauri build` against an existing encrypted database to verify seamless `v5` → `v6` upgrade + encrypted pre-migration snapshot creation.
3. Run Linux/Windows OS keyring smoke tests, configure Developer ID macOS signing/notarization, and tag `v0.1.0`.
