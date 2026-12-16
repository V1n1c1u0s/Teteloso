# Backlog — teteloso

## Now (Active Sprint)
- [ ] **Create `AGENTS.md` and verify `prompts/system/teteloso-architect.md`** — Ensure architecture rules, `pt-BR` UI vs. English code/commits, naming conventions, and GitHub Flow + Conventional Commits are documented.
- [x] **Register dependencies in `DEPENDENCIES.md`** — Document the pipeline CLI tools (Inkscape and FFmpeg) and application stack prerequisites.
- [x] **Build Inkscape CLI vectorization pipeline (`infra/brand/`)** — Convert the flame-free mascot, flame-bearing mascot, and `teteloso` lockup into transparent SVGs in `data/processed/brand/` and sync them to `public/assets/brand/`; outputs are raster-backed because this Inkscape CLI setup did not provide usable multi-color path tracing.
- [x] **Add SVG validation and scorecard (`evals/`)** — Validate all three processed/public brand SVGs and record the pipeline result in `evals/scorecards/`.
- [x] **Scaffold dashboard & core architecture (`Task 01`)** — Added Rust and TypeScript Clean Architecture foundations, DTO/gateway contracts with browser in-memory fallback, SQLCipher migration `v1`, dashboard shell/widgets, `CTRL + K` search, and starter tests. Persistence/use-case wiring is still pending.

## Next
- [ ] **Register agent skill/tool (`agents/`)** — Wrap the `infra/brand/` vectorization workflow for repeatable agent execution.
- [ ] **Add domain evaluation tests (`evals/`)** — Cover domain business rules and record results in `evals/scorecards/`.
- [x] **Connect dashboard to application services** — Tauri dashboard reads task, category, notification, backup, and database-health data through Rust use cases and encrypted SQLite repositories; mark-all-read is persisted.
- [x] **Add secure key management and persistence tests** — Provision a random SQLCipher key through the OS credential store; cover key reuse/failure, encrypted database initialization/reopening, migration, invalid keys, and persisted notification updates. Verify live OS keyring behavior on target platforms during desktop smoke testing.
- [x] **Implement the Tarefas window and task creation (`Task 04`)** — Add a routed task list, validation, create/progress flows, encrypted SQLite persistence, atomic task-created notifications, and browser-mode shared state. Desktop E2E and real keyring startup smoke tests remain follow-ups.
- [x] **Build the remaining screen content** — Add routed Agenda, Notificações, Relatórios, and Configurações views. Agenda and reports reflect available task data, notification read state uses the existing gateway, and local preferences are stored on-device; native calendar-event/reminder and startup/tray operations are not yet wired.
- [x] **Match screen references and simulate daily use (`Task 05`)** — Rework reference layouts, add versioned task priority/tag/event/history and notification-category persistence, add isolated encrypted synthetic test profiles, and capture all six routes with Playwright. OS-level reminders, focus-time tracking, platform keyring smoke tests, and packaging remain follow-ups.
- [ ] **Add focus-session tracking and native reminders** — Persist start/stop focus sessions for the Reports `Tempo` metric and schedule configured calendar/task reminders through native desktop notifications.
- [ ] **Run platform release checks** — Verify OS credential-store behavior on each target and package the Tauri desktop build.

## Later
- [ ] **Local backup & key-management polish** — Refine backup timestamp telemetry and invalid-key error handling.
- [ ] **Desktop release packaging (`v0.1.0`)** — Verify Tauri production bundle and tag release on `main`.
