# Execution Plan — teteloso

## Objective
Build **teteloso**, a high-performance local-first desktop productivity application using **Tauri (Rust)**, **Next.js (TypeScript)**, and **Clean Architecture**, with a dark sci-fi UI in `pt-BR`.

## Phases & Milestones

### Phase 1: AI Workflow, Brand Assets & Vector Pipeline
- Establish AI workflow files (`AGENTS.md`, `prompts/system/teteloso-architect.md`, `prompts/tasks/`), tracking docs (`DEPENDENCIES.md`, `PICKUP.md`, `PLANNING/`), and Git conventions (**GitHub Flow** + **Conventional Commits**).
- Place raw assets in `data/raw/brand/` and `data/raw/ui/`.
- Build the Inkscape CLI vectorization pipeline under `infra/brand/` to generate transparent `.svg` brand assets in `data/processed/brand/` and sync runtime assets to `public/assets/brand/`, plus `infra/brand/build-app-icons.mjs` for multi-resolution desktop/tray PNG & `.icns` icons.
- Add automated validation checks in `evals/tests/` and log results in `evals/scorecards/`.

### Phase 2: Core Architecture & Encrypted Local Persistence (Rust)
- Implement pure domain entities, value objects, errors, and business rules in `src-tauri/src/domain/` without Tauri or database coupling.
- Define application use cases and repository/telemetry traits in `src-tauri/src/application/`.
- Implement encrypted SQLite persistence with safe versioned migrations (`v1`–`v4`), system health/backup telemetry, and thin `#[tauri::command]` adapters in `src-tauri/src/infrastructure/` and `src-tauri/src/interfaces/`.
- Cover domain rules with unit tests and encrypted SQLite behavior with integration tests.
- Dashboard repositories, application aggregation, encrypted app-data startup, OS-backed key provisioning, debug/release storage + keyring isolation (`ADR 0004`), database health/backup reads, and persistent notification/reminder/preference state (`v4`) are implemented; cross-platform keyring smoke tests on Windows/Linux remain.

### Phase 3: Decoupled Dashboard & Desktop Integration (Next.js + Tauri)
- Define TypeScript DTO contracts and gateway/repository abstractions (with automatic in-memory fallback outside Tauri).
- Build all six screens matching `data/raw/ui/*.png`: Dashboard (`/`), Tarefas (`/tarefas`), Agenda (`/agenda`), Notificações (`/notificacoes`), Relatórios (`/relatorios`), and Configurações (`/configuracoes`), sharing the fixed sidebar, `Status do Sistema` card, and topbar with `CTRL + K` global search.
- Replaced `window.confirm()` with in-app `ConfirmDialog` and `<input type="datetime-local">` with WebKit-safe `DateTimeFields` (`ADR 0007`).
- Task 5 added isolated synthetic test profiles, repeatable fixed-clock multi-day tests, Playwright screen captures at 1536×1024, and CRUD/navigation workflow coverage. Browser fixtures and desktop encrypted test databases remain separate from production user data.
- Native macOS desktop integration is wired: `UNUserNotificationCenter` delivery for `.app` bundles with foreground banners, click-to-open navigation, and local ad-hoc bundle signing (`ADR 0005`), plus Menu Bar background execution (`tray-icon`), `Cmd+Q` hide-from-Dock (`ActivationPolicy::Accessory`), and runtime transparent Dock icon (`ADR 0006`).
- Focus-time tracking and OS launch-at-login (`Iniciar com o sistema`) remain intentionally disabled/future work until implemented.

### Phase 4: Security Hardening, Data Safety & Architecture Refinement
- **Task 06 (`prompts/tasks/06-security-hardening-dev-isolation-and-webview.md`):** Completed (`ADR 0004`, `ADR 0008`) — debug/release DB and OS keyring isolation (`S1`, PR #7), loopback Next.js dev server (`127.0.0.1`, `S2`), hardened CSP without `'unsafe-inline'` in `script-src` + release-only `Object.freeze(Object.prototype)` (`S3`), least-privilege Tauri v2 `capabilities/main.json` + explicit `build.rs` command allowlist + `on_navigation` guard + allowlisted `open_external_url` via `tauri-plugin-opener` (`S4`), `Zeroizing` key generation/handling (`S6`), sanitized structured `CommandErrorDto` IPC errors (`S8`), Unix `0700`/`0600` DB permissions (`S9`), and runtime `localStorage` preference validation (`S10`).
- **Task 07 (`prompts/tasks/07-data-safety-migrations-backups-and-ci.md`):** Completed (`ADR 0009`) — fail-closed schema downgrade guard (`UnsupportedSchemaVersion`) with encrypted pre-migration snapshots (`sqlcipher_export`, `0600`), migration `v5` `CHECK` constraints on `tasks` with `PRAGMA foreign_key_check`, real passphrase-protected encrypted backup flow (`create_encrypted_backup` / `list_backups` + Settings → Backup UI), `ADR 0009` threat model & recovery guide, and `@biomejs/biome` frontend linting enforced in `.github/workflows/ci.yml`.
- **Task 08 (`prompts/tasks/08-architecture-concurrency-contracts-and-cleanup.md`):** Completed (`ADR 0010`) — all 24 Tauri commands execute asynchronously off the UI thread (`spawn_blocking` + `parking_lot::Mutex`), `PRAGMA quick_check` is cached (5-min TTL), `AppState` is encapsulated with zero `serde` in `domain/`/`application/`, focused endpoints (`list_tasks`, `list_calendar_events`, `list_notifications`, `get_reports_summary`) are wired across Rust & TypeScript, `AppShell` displays an explicit `pt-BR` demo banner in browser mode, timestamps are standardized to UTC RFC 3339 (`v6`) with dynamic `overdue` derivation and `chrono` replaced by `jiff` (clearing `src-tauri/deny.toml` to `ignore = []`), `CalendarEvent` emits event-specific domain errors, and brand SVGs are consolidated into single-source `public/assets/brand/` synced automatically on `predev`/`prebuild`.
- **Task 09 (`prompts/tasks/09-refine-ui-visual-fidelity-to-references.md`):** Completed — refined typography (`@fontsource/inter`), Title Case vs. Dashboard uppercase consistency, luminous blue CTAs/glows, layout grid organization, component polish, and `DD/MM` formatting across all six screens, verified with updated Playwright captures (`evals/traces/task-9/`) and scorecard (`evals/scorecards/2026-12-25-task-9-ui-reference-fidelity.md`).
