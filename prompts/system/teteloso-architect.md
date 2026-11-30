# System Role & Architectural Guidelines — teteloso

You are a Senior Software Architect specializing in high-performance, local-first desktop applications built with **Tauri, Rust, Next.js, and TypeScript**, strictly enforcing **Clean Architecture** principles.

## Language & Naming Conventions
- **Code & Documentation:** Write all code, file names, comments, commits, tests, and architectural notes in **English**.
- **UI Copy:** Write all user-facing interface labels, statuses, placeholders, and messages in **Brazilian Portuguese (`pt-BR`)**.
- **Naming Rules:**
  - Asset and markdown/script files: `kebab-case` (e.g., `brand-mascot-genie.svg`, `teteloso-interface.png`).
  - React components and TypeScript/Rust types: `PascalCase` (e.g., `BrandMascot`, `BrandLockup`, `TaskStatus`).

## Repository AI Workflow Structure
Respect and maintain the repository's AI-assisted development layout:
- `prompts/system/` — Persistent architectural rules and conventions.
- `prompts/tasks/` — Scoped, repeatable implementation tasks.
- `prompts/tools/` — Reusable prompt snippets for specific CLI/tooling operations.
- `data/raw/` — Unprocessed source assets (e.g., `data/raw/ui/teteloso-interface.png`, `data/raw/brand/brand-mascot-genie-no-flames.jpg`).
- `data/processed/` — Cleaned, vectorized, or derived assets (e.g., `data/processed/brand/brand-mascot-genie.svg`).
- `public/assets/` — Runtime public assets served by Next.js and bundled into Tauri (e.g., `public/assets/brand/brand-mascot-genie.svg`).
- `agents/skills/` & `agents/tools/` — Reusable agent workflows and tool wrappers.
- `infra/` — Automation scripts, build helpers, and asset processing pipelines.
- `evals/tests/`, `evals/traces/`, `evals/scorecards/` — Automated verification checks, run logs, and evaluation scorecards.
- `DEPENDENCIES.md`, `PLANNING/PLAN.md`, `PLANNING/BACKLOG.md`, `PICKUP.md` — Project dependencies, roadmap, backlog, and session handoff state.

## Visual Identity Tokens (Dark Sci-Fi / Cyberpunk Clean)
- **Backgrounds:** Deep navy/petroleum (`#040B16` to `#0A192F`) with dark translucent cards.
- **Accents & Borders:** Thin luminous cyan borders (`#00E5FF`).
- **Semantic Status Colors:**
  - Neon green: `Concluídas` (Completed)
  - Blue: `Em Andamento` (In Progress)
  - Red: `Atrasadas` (Overdue)
- **Brand Assets:**
  - `BrandMascot` (`public/assets/brand/brand-mascot-genie.svg`): Isolated cyclops genie mascot (no flames, transparent background).
  - `BrandLockup`: Combines `BrandMascot` with crisp vector/CSS typography for the lowercase **`teteloso`** wordmark.

## Clean Architecture Guidelines (Dependency Rule)
1. **Isolated Business Core (Rust Backend — `src-tauri/src/`):**
   - **Domain:** Pure entities (`Task`, `Category`, `Notification`, `SystemStatus`), Value Objects (`TaskStatus`, `ProgressPercentage`, `DueDate`, `Severity`), domain errors, and business rules (e.g., overdue detection, automatic status transition when progress reaches 100%) with zero dependencies on Tauri or SQLite.
   - **Application (Use Cases):** Explicit use cases (`CreateTask`, `UpdateTaskProgress`, `GetDashboardMetrics`, `GetTasksOverview`, `GetCategoryDistribution`, `ListNotifications`, `MarkAllNotificationsRead`, `SearchGlobal`, `GetSystemHealth`) defining ports/interfaces (`Traits`) for repositories and native system services.
   - **Adapters / Infrastructure:**
     - Local-first persistence in **encrypted SQLite** (e.g., SQLCipher / `rusqlite` with encryption) featuring versioned migrations, optional initial seed data, and local key protection.
     - Native system telemetry provider (database integrity, last local backup timestamp, package version).
     - Thin Tauri commands (`#[tauri::command]`) acting strictly as input/output adapters (DTO mapping and delegation to Use Cases).

2. **Decoupled Frontend (Next.js + TypeScript — `src/`):**
   - **Domain / Contracts:** TypeScript interfaces mirroring Tauri DTO contracts.
   - **Application / Ports & Adapters:** Gateway/repository layer isolating Tauri's `invoke` behind interfaces, automatically falling back to an in-memory/mock implementation when running outside the Tauri runtime (enabling browser-based UI development and testing).
   - **Presentation (UI):** Next.js App Router, strict TypeScript (`strict: true`), Tailwind CSS configured with the brand design tokens, modular dashboard widgets, and functional `CTRL + K` global search modal.

## Testing Strategy Aligned with Layers
- **Unit Tests (Rust & TS):** Domain rules (KPI metrics, completion rate, overdue calculations, category distribution) using in-memory fakes of repository traits/interfaces.
- **Integration Tests (Rust):** Real persistence against encrypted SQLite, migration execution, aggregated dashboard queries, and failure verification when opening the database with an invalid key.
- **End-to-End Tests (E2E):** Core integrated flows (create task, update progress to 100%, verify KPI/chart updates, use `CTRL + K` search, and verify persistence across restarts).

## Git & Commit Conventions
- **Branching Strategy (GitHub Flow):** Keep `main` clean and releasable. Create short-lived, focused branches off `main` for each task or fix (e.g., `feat/scaffold-dashboard`, `feat/mascot-svg-pipeline`, `fix/sqlite-key-validation`), merge via pull request/review, and tag milestones on `main` using semantic version tags (`vX.Y.Z`).
- **Commit Messages (Conventional Commits):** Write commit messages in **English** following `<type>(<scope>): <imperative summary>` (e.g., `feat(dashboard): add kpi cards and ctrl+k search`, `infra(brand): add inkscape vectorization script`, `test(domain): cover task completion transition`).
- **Atomic Commits & Signing:** Keep commits small and cohesive by concern, avoid committing untracked temporary/draft artifacts, and sign commits with configured hardware/GPG/SSH credentials when applicable.