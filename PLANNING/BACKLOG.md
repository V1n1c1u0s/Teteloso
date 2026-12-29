# Backlog — teteloso

## Now (Active Sprint)
- [x] **Create `AGENTS.md` and verify `prompts/system/teteloso-architect.md`** — Documented architecture rules, `pt-BR` UI vs. English code/commits, naming conventions, and GitHub Flow + Conventional Commits.
- [x] **Register dependencies in `DEPENDENCIES.md`** — Documented pipeline CLI tools (Inkscape and FFmpeg) and application stack prerequisites.
- [x] **Build Inkscape CLI vectorization pipeline (`infra/brand/`)** — Converted the flame-free mascot, flame-bearing mascot, and `teteloso` lockup into transparent SVGs in `data/processed/brand/` and synced them to `public/assets/brand/`; outputs are raster-backed because this Inkscape CLI setup did not provide usable multi-color path tracing.
- [x] **Add SVG validation and scorecard (`evals/`)** — Validated all three processed/public brand SVGs and recorded the pipeline result in `evals/scorecards/`.
- [x] **Scaffold dashboard & core architecture (`Task 01`)** — Added Rust and TypeScript Clean Architecture foundations, DTO/gateway contracts with browser in-memory fallback, SQLCipher migration `v1`, dashboard shell/widgets, `CTRL + K` search, and starter tests.
- [x] **Record architecture decisions (`PLANNING/adr/0004`–`0007`)** — Documented debug/release storage isolation, native macOS `UNUserNotificationCenter` delivery + ad-hoc signing, macOS Menu Bar/`Cmd+Q`/Dock icon lifecycle, and WebKit-safe date/time & confirmation controls.
- [x] **AI workflow hygiene, templates, and CI baseline** — Synced `AGENTS.md`, `teteloso-architect.md`, `PICKUP.md` (+ `PLANNING/CHANGELOG.md`), `DEPENDENCIES.md`, `.gitignore`, and ADRs `0001`–`0003`; rebased Tasks `06`–`08`; added `task-brief-template.md` and `scorecard-template.md`; landed `.github/workflows/ci.yml`, `.github/dependabot.yml`, `rust-toolchain.toml`, `src-tauri/deny.toml`, and `engines.node`; fixed pre-existing `clippy` lints.
- [ ] **Security hardening: WebView defense, capabilities, and key hygiene (`Task 06` remaining)** — Bind dev server to `127.0.0.1`, harden CSP, add Tauri v2 capabilities/command allowlist/navigation guard, complete `Zeroizing`, sanitize IPC errors, enforce Unix `0700`/`0600` permissions, and validate `localStorage` preferences. *(Debug DB/keyring isolation S1 completed in PR #7.)*

## Next
- [ ] **Register agent skill/tool (`agents/`)** — Wrap the `infra/brand/` vectorization workflow for repeatable agent execution.
- [ ] **Add domain evaluation tests (`evals/`)** — Cover domain business rules and record results in `evals/scorecards/`.
- [x] **Connect dashboard to application services (`Task 03`)** — Tauri dashboard reads task, category, notification, backup, and database-health data through Rust use cases and encrypted SQLite repositories; mark-all-read is persisted.
- [x] **Add secure key management and persistence tests** — Provisioned a random SQLCipher key through the OS credential store; covered key reuse/failure, encrypted database initialization/reopening, migration, invalid keys, and persisted notification updates.
- [x] **Implement the Tarefas window and task creation (`Task 04`)** — Added routed task list, validation, create/progress flows, encrypted SQLite persistence, atomic task-created notifications, and browser-mode shared state.
- [x] **Build the remaining screen content** — Added routed Agenda, Notificações, Relatórios, and Configurações views with persisted calendar events, notification read/delete state, and device/backend preferences (`launchAtLogin` remains future work).
- [x] **Match screen references and simulate daily use (`Task 05`)** — Reworked reference layouts, added versioned task priority/tag/event/history and notification-category persistence (`v2`–`v3`), added isolated encrypted synthetic test profiles, and captured all six routes with Playwright.
- [x] **UI visual fidelity & layout polish (`Task 09`)** — Closed audited visual, typographic, grid-organization, and component-styling gaps across all six screens against `data/raw/ui/*.png` without fabricating data, verified via updated Playwright captures (`evals/traces/task-9/`) and scorecard.
- [x] **Fix WebKit confirmation dialogs and local date/time inputs (PRs #4, #6)** — Replaced `window.confirm()` with an in-app `ConfirmDialog` and `<input type="datetime-local">` with split `DateTimeFields` + `src/domain/date-time.ts` helpers.
- [x] **Isolate debug database and OS keyring from release (`Task 06` S1, PR #7)** — Separated `cargo tauri dev` into `app_data_dir/dev/teteloso-dev.sqlite3` and `com.teteloso.desktop.dev` with fail-closed symlink/path guards.
- [x] **Add native desktop notifications, rich alerts, and macOS Menu Bar background mode (PRs #5, #8, #9, #10)** — Added migration `v4` (`delivered_reminders` + `app_preferences`), 30s background evaluator + immediate checks, rich notification copy, native macOS `UNUserNotificationCenter` delivery with ad-hoc bundle signing (`signingIdentity: "-"`), transparent runtime Dock icon, Menu Bar tray menu on left/right click, and `Cmd+Q` hide-from-Dock background lifecycle.
- [ ] **Data safety: schema guards, backups, threat model, and frontend linting (`Task 07`)** — Reject schema downgrades with pre-migration encrypted snapshots, add migration `v5` `CHECK` constraints on `tasks`, wire encrypted backup/recovery (or gate unfinished tabs), publish `ADR 0008` threat model, and add frontend ESLint/Biome linting to CI.
- [ ] **Architecture refactor: concurrency, contracts, UTC time (`v6`), and asset hygiene (`Task 08`)** — Move remaining 15 synchronous DB commands off the main thread, cache `PRAGMA quick_check`, remove `serde` from domain and encapsulate `AppState`, split `get_dashboard`, prevent silent in-memory fallback, migrate timestamps to UTC (`v6`) with dynamic `overdue`, separate `CalendarEvent` errors, and unify SVG asset sources + trace binary hygiene.
- [ ] **Add focus-session tracking** — Persist start/stop focus sessions for the Reports `Tempo` metric.
- [ ] **Run platform release checks** — Verify OS credential-store behavior on Linux/Windows, replace ad-hoc macOS signing with Developer ID + Hardened Runtime + Notarization, and package public builds.

## Later
- [ ] **Launch at login integration** — Wire OS startup registration for the Configurações → Geral `Iniciar com o sistema` toggle.
- [ ] **Local backup & key-management polish** — Refine backup timestamp telemetry and invalid-key error handling.
- [ ] **Desktop release packaging (`v0.1.0`)** — Verify signed/notarized production bundles and tag release on `main`.
