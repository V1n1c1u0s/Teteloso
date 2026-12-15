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
- Implement encrypted SQLite persistence (migration `v1`), system health/backup telemetry, and thin `#[tauri::command]` adapters in `src-tauri/src/infrastructure/` and `src-tauri/src/interfaces/`.
- Cover domain rules with unit tests and encrypted SQLite behavior with integration tests.
- Dashboard repositories, application aggregation, encrypted app-data startup, OS-backed key provisioning, database health/backup reads, and persistent notification read state are implemented; real platform keyring smoke tests remain.

### Phase 3: Decoupled Dashboard & Desktop Integration (Next.js + Tauri)
- Define TypeScript DTO contracts and gateway/repository abstractions (with automatic in-memory fallback outside Tauri).
- Build the dashboard UI matching `data/raw/ui/teteloso-interface.png`: fixed sidebar, `Status do Sistema` card, topbar with `CTRL + K` global search, 4 KPI cards, task performance chart + completion gauge, calendar + upcoming tasks, filterable tasks overview, category donut chart, and notifications panel.
- Run E2E tests across core workflows and package desktop builds (`v0.1.0` tag).
- The existing dashboard now consumes Tauri dashboard DTOs in desktop mode and retains the in-memory browser fallback. Historical chart series are intentionally still illustrative pending a task-history schema.
- The `/tarefas` route now shares the app shell and provides task listing, filtering/search, creation, and progress updates. Desktop writes use application use cases and encrypted SQLite; task creation and its notification are committed atomically.
- `/agenda`, `/notificacoes`, `/relatorios`, and `/configuracoes` now share the app shell. Agenda displays saved task deadlines, notifications can be marked read through the existing gateway, reports use current persisted metrics (without invented history), and preferences are stored locally. Native calendar events/reminders and startup/tray integration remain future work.
