# Task 04: Build the Tarefas Window and Persist Task Creation

## Objective

Implement a real Tarefas screen in teteloso where users can view and add tasks. Persist desktop data through the existing Rust application layer and encrypted SQLite, and ensure newly created tasks—and their creation notifications—appear in the dashboard.

This must be a working feature, not a mock form or hard-coded list.

## Read Before Coding

Read and follow:

- `AGENTS.md`
- `prompts/system/teteloso-architect.md`
- `PICKUP.md`
- `PLANNING/PLAN.md`
- `PLANNING/BACKLOG.md`
- `DEPENDENCIES.md`
- `src/domain/dashboard-dto.ts`
- `src/presentation/components/dashboard.tsx`
- `src/infrastructure/tauri-dashboard-gateway.ts`
- `src-tauri/src/domain/task.rs`
- `src-tauri/src/application/ports.rs`
- `src-tauri/src/application/use_cases.rs`
- `src-tauri/src/infrastructure/persistence/repositories.rs`
- `src-tauri/src/infrastructure/persistence/migrations/v1_initial_schema.sql`
- `src-tauri/src/interfaces/commands.rs`

The dashboard persistence work is on `feat/dashboard-persistence-integration` or a descendant of it. Start from a branch containing that work; do not assume it has already been merged into `main`. Inspect the working tree and preserve unrelated changes.

## Current State

- The Next.js App Router currently exposes `/` with the dashboard.
- The sidebar's `Tarefas` link is not a real page.
- Tauri dashboard reads use `get_dashboard`; the Rust `TaskRepository` currently reads tasks but does not create or update them.
- The encrypted SQLite v1 schema already has task fields for `title`, `description`, `category`, `progress`, `status`, and `due_at`.
- Notifications can be read and marked as read, but there is no application flow to create one.
- Browser development uses an in-memory gateway; desktop uses Tauri commands and encrypted SQLite.
- A new desktop database intentionally starts empty. Do not insert demo data into real user databases.

## Scope

### 1. Add a Tarefas screen

- Implement a real `/tarefas` page and connect it to the existing sidebar navigation.
- Reuse the existing app shell, sidebar, topbar, brand, dark sci-fi style, responsive behavior, and design tokens. Avoid duplicating the shell or redesigning the dashboard.
- Make the active navigation item reflect the current route.
- Keep the Dashboard route and its existing interactions working.
- Provide a useful `pt-BR` empty state with a direct action to create the first task.
- Provide loading, error, and retry states.

### 2. List and find tasks

Show persisted tasks with, at minimum:

- Title and category.
- Description when present.
- Progress.
- Status.
- Due date/time or a clear “Sem prazo” label.

Provide local search by title/category and practical status filters. Handle an empty task list and empty filter results without broken charts, `NaN`, or misleading counts.

### 3. Create a task

Provide an accessible modal, dialog, or side panel with:

- Required title.
- Required category. Allow users to enter a new category as well as reuse existing categories; do not require a pre-existing category row.
- Optional description.
- Optional due date and time.

New tasks start at 0% progress unless there is a clear, tested reason to offer another initial value. Validate and trim input on both frontend and backend. Show concise validation and persistence errors in `pt-BR`. Prevent duplicate submissions while saving.

Derive status using domain rules rather than trusting a client-supplied status:

- 100% progress means `completed`.
- 0% progress means `not_started`, unless the due date is already past, in which case use `overdue`.
- Progress between 1% and 99% means `in_progress`, unless the due date is past, in which case use `overdue`.

Do not add fields to migration v1. If a new persisted field is genuinely required, add a safe, versioned migration; do not modify or destructively replace v1.

### 4. Persist through Clean Architecture

- Add or extend domain validation and task construction/update rules in Rust.
- Add application use cases and repository ports for task creation, listing, and progress updates.
- Implement SQLite repository operations using the existing managed encrypted database connection.
- Add thin Tauri commands and typed DTO mapping. Do not put business rules or SQL in UI components or command handlers.
- Generate collision-resistant task and notification IDs; do not use fixed IDs.
- Preserve the OS-backed encryption-key flow. Never hard-code, expose, log, or weaken database-key handling.
- If task creation generates a notification, persist both atomically so a failed notification write cannot leave a partially completed create operation.

### 5. Keep the dashboard and browser fallback in sync

When a task is created or updated:

- Refresh or invalidate dashboard data so task totals, category distribution, upcoming tasks, task overview, search results, and notification badges reflect persisted state.
- Create a real `info` notification for task creation, with a useful title/message and timestamp, so the notification panel reflects the event.
- Do not create fake notifications or demo tasks in desktop mode.
- Keep browser mode functional. Task and notification operations must use shared in-memory state across Dashboard and Tarefas navigation; separate gateway instances must not make tasks disappear when changing routes.
- Keep Tauri and TypeScript contracts aligned, including `camelCase` DTO serialization and optional descriptions.

A user-created task must remain visible after navigating away, returning, and restarting the desktop app.

### 6. Progress updates

Allow the user to update progress from the Tarefas screen using a simple, accessible control. Apply the same status rules in the domain layer and persist the update. Verify that changing progress to 100% changes status to completed and updates dashboard metrics.

Do not implement unrelated modules or a full task-deletion workflow in this task.

### 7. Visual and accessibility requirements

- All user-facing UI copy must be in Brazilian Portuguese (`pt-BR`); code, comments, and tests must be in English.
- Follow the existing navy/petroleum, cyan-border, and semantic status-color style.
- Keep the view usable at narrow/mobile widths as well as desktop.
- Use semantic controls, visible focus states, labels, accessible validation/error announcements, and sensible dialog focus/Escape behavior.
- Do not present mock or illustrative data as real persisted data.

## Tests and Verification

Add meaningful tests at each relevant layer:

- Rust domain tests for title/category validation and status derivation at progress boundaries and with past/future/no due dates.
- Application tests for successful creation, validation failures, progress updates, and repository failures.
- SQLite tests for task creation, listing, updates, and atomic task-plus-notification persistence/rollback.
- Tauri DTO/command contract tests where practical.
- Vitest tests for browser-mode create/list/update behavior, validation, and shared state across gateway instances or routes.
- Add E2E coverage if an E2E harness already exists; do not introduce an unrelated test framework solely for this task.

Run and report the results of:

- `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`
- `cargo test --manifest-path src-tauri/Cargo.toml`
- `cargo check --manifest-path src-tauri/Cargo.toml --all-targets`
- `npm run typecheck` from `src/`
- `npm test` from `src/`
- `npm run build` from `src/`
- E2E tests if available

## Completion Criteria

- Clicking `Tarefas` opens a real task-management screen.
- A user can add a task, see it in the list, and update its progress.
- Desktop task and notification writes use encrypted SQLite and survive app restart.
- Creating a task generates a persisted notification.
- Dashboard totals, categories, upcoming tasks, and notification indicators reflect the new data.
- Browser mode remains usable and shares task state across navigation.
- Empty, loading, and error states work without misleading data.
- All relevant checks pass, or environment-specific failures are reported accurately.

Update `PICKUP.md`, `PLANNING/PLAN.md`, and `PLANNING/BACKLOG.md` with completed work and follow-ups. Report files changed, tests run/results, and any limitations. Do not commit or push unless explicitly requested.
