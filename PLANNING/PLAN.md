# Execution Plan — teteloso

## Objective
Build **teteloso**, a high-performance local-first desktop productivity application using **Tauri (Rust)**, **Next.js (TypeScript)**, and **Clean Architecture**, with a dark sci-fi UI in `pt-BR`.

## Phases & Milestones

### Phase 1: AI Workflow, Brand Assets & Vector Pipeline
- Establish AI workflow files (`AGENTS.md`, `prompts/system/teteloso-architect.md`, `prompts/tasks/`), tracking docs (`DEPENDENCIES.md`, `PICKUP.md`, `PLANNING/`), and Git conventions (**GitHub Flow** + **Conventional Commits**).
- Place raw assets in `data/raw/brand/` and `data/raw/ui/`.
- Build the Inkscape CLI vectorization pipeline under `infra/brand/` to generate transparent `.svg` brand assets in `data/processed/brand/` and sync runtime assets to `public/assets/brand/`.
- Add automated validation checks in `evals/tests/` and log results in `evals/scorecards/`.

### Phase 2: Core Architecture & Encrypted Local Persistence (Rust)
- Implement pure domain entities, value objects, errors, and business rules in `src-tauri/src/domain/` without Tauri or database coupling.
- Define application use cases and repository/telemetry traits in `src-tauri/src/application/`.
- Implement encrypted SQLite persistence with safe versioned migrations (`v1+`), system health/backup telemetry, and thin `#[tauri::command]` adapters in `src-tauri/src/infrastructure/` and `src-tauri/src/interfaces/`.
- Cover domain rules with unit tests and encrypted SQLite behavior with integration tests.
- Dashboard repositories, application aggregation, encrypted app-data startup, OS-backed key provisioning, database health/backup reads, and persistent notification read state are implemented; real platform keyring smoke tests remain.

### Phase 3: Decoupled Dashboard & Desktop Integration (Next.js + Tauri)
- Define TypeScript DTO contracts and gateway/repository abstractions (with automatic in-memory fallback outside Tauri).
- Build the dashboard UI matching `data/raw/ui/teteloso-interface.png`: fixed sidebar, `Status do Sistema` card, topbar with `CTRL + K` global search, 4 KPI cards, task performance chart + completion gauge, calendar + upcoming tasks, filterable tasks overview, category donut chart, and notifications panel.
- Run E2E tests across core workflows and package desktop builds (`v0.1.0` tag).
- The dashboard consumes Tauri dashboard DTOs in desktop mode and retains the in-memory browser fallback. Task activity history, task priority/tags, calendar events, and notification categories are persisted through migrations v2–v3; reports only chart recorded history.
- The `/tarefas` route now shares the app shell and provides task listing, filtering/search, creation, and progress updates. Desktop writes use application use cases and encrypted SQLite; task creation and its notification are committed atomically.
- `/agenda`, `/notificacoes`, `/relatorios`, and `/configuracoes` share the app shell and follow their raw UI reference structure. Agenda events and notification read state persist; reports use recorded history and show explicit no-data states. Settings preferences are device-local; OS startup/tray and scheduled native reminders remain future work.
- Task 5 adds isolated synthetic test profiles, repeatable fixed-clock multi-day tests, Playwright screen captures at 1536×1024, and CRUD/navigation workflow coverage. Browser fixtures and desktop encrypted test databases are separate from production user data.
- Focus-time tracking is intentionally not simulated as a real feature until its persistence workflow is implemented. Native OS notifications and scheduled calendar/task reminders are now wired via `tauri-plugin-notification`, schema migration `v4` (`delivered_reminders` + `app_preferences`), and a 30-second background evaluator.

### Phase 4: Security Hardening, Data Safety & Architecture Refinement
- **Task 06 (`prompts/tasks/06-security-hardening-dev-isolation-and-webview.md`):** Isolate debug database and OS keyring entries from release data, bind `next dev` to `127.0.0.1`, tighten CSP (`script-src` without `'unsafe-inline'`, `base-uri`, `form-action`, `frame-ancestors`, `object-src`), add explicit Tauri v2 capabilities/command allowlist/navigation guard, complete `Zeroizing` key cleanup, sanitize IPC errors, enforce `0700`/`0600` Unix permissions, and validate `localStorage` preferences.
- **Task 07 (`prompts/tasks/07-data-safety-migrations-backups-and-ci.md`):** Fail closed on schema downgrades with pre-migration encrypted snapshots, add `v4` SQLite `CHECK` constraints on `tasks`, deliver an encrypted backup/recovery flow (or gate unfinished Settings UI honestly), document the security threat model and release-signing posture in an ADR, and add GitHub Actions CI + dependency auditing.
- **Task 08 (`prompts/tasks/08-architecture-concurrency-contracts-and-cleanup.md`):** Offload database commands from the Tauri main thread (`async` + worker/pool), cache `PRAGMA quick_check`, tighten Clean Architecture boundaries (encapsulate `AppState`, remove `serde` from pure domain), split `get_dashboard` into screen-level endpoints, surface an explicit demo banner for non-Tauri browser mode, standardize timestamps to UTC with dynamic `overdue` derivation, add event-specific domain errors, and unify duplicated SVG assets.
- **Task 09 (`prompts/tasks/09-refine-ui-visual-fidelity-to-references.md`):** Completed — refined typography (`@fontsource/inter`), Title Case vs. Dashboard uppercase consistency, luminous blue CTAs/glows, layout grid organization, component polish, and `DD/MM` formatting across all six screens, verified with updated Playwright captures (`evals/traces/task-9/`) and scorecard (`evals/scorecards/2026-12-25-task-9-ui-reference-fidelity.md`).
