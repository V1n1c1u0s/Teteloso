# Task 03: Connect the Dashboard to Encrypted Local Persistence

## Context

Connect teteloso's existing Next.js dashboard to Rust application services and encrypted SQLite. Replace seeded/in-memory data in the Tauri runtime with persisted local data while preserving the in-memory gateway for browser development and tests.

Before implementation, read `AGENTS.md`, `prompts/system/teteloso-architect.md`, `PICKUP.md`, `PLANNING/PLAN.md`, `PLANNING/BACKLOG.md`, and `DEPENDENCIES.md`. Inspect the current implementation and preserve unrelated work.

## Current State

- Dashboard UI: `src/presentation/components/dashboard.tsx`.
- Frontend contracts and gateway: `src/domain/dashboard-dto.ts`, `src/application/`, and `src/infrastructure/`.
- `TauriDashboardGateway` currently loads task and notification data from `InMemoryDashboardGateway` and only invokes `get_system_health`.
- Rust has a `GetDashboardMetrics` use case and repository/provider traits, but no concrete task/notification repositories or complete dashboard query wiring.
- SQLCipher schema v1 is `src-tauri/src/infrastructure/persistence/migrations/v1_initial_schema.sql`; it defines tasks, notifications, system health, and backups.
- `EncryptedDatabase::open` accepts a key, but secure key acquisition and database initialization are not wired into Tauri startup.
- The performance chart, trends, dates, server status, and some controls in the dashboard are hard-coded. There is no task-history table in schema v1.

## Scope and Requirements

### 1. Secure database startup

- Store the database in Tauri's app data directory.
- Acquire or provision its encryption key using OS-backed secure storage. Never hard-code or log the key, and never silently substitute an insecure fallback.
- Manage database/application state through Tauri in a concurrency-safe way.
- Return useful errors without exposing secrets.
- If secure key storage cannot be implemented safely for the current platform/configuration, report the blocker instead of weakening encryption.

### 2. Backend dashboard and notification flows

- Implement concrete SQLite adapters for task and notification repositories, plus system-health/backup telemetry as appropriate.
- Add application use cases to produce the existing dashboard DTO data: totals by task status, completion rate, category distribution, task list, upcoming tasks, notifications, and system health.
- Implement persistent “mark all notifications as read.”
- Keep domain and application layers independent of Tauri and rusqlite. Keep Tauri commands thin and map results/errors to DTOs.
- Serialize DTO fields in camelCase to match the TypeScript contracts, updating contracts only where necessary.
- Do not seed or overwrite user data during normal startup. If development seed data is needed, make it explicitly optional and safe for an existing database.
- Handle empty datasets and zero-task percentage calculations safely.

### 3. Frontend integration

- Make the Tauri gateway invoke the new dashboard and notification commands.
- Preserve the in-memory gateway for browser-based development and tests.
- Preserve the current dashboard layout and interactions; make only changes required to consume real data and show appropriate loading/error states.
- Do not present static chart lines, trends, dates, server status, or connection status as live data. Do not fabricate historical chart data. Keep the existing chart clearly identified as placeholder data or document a focused follow-up for real task-history support.

### 4. Tests and verification

- Add Rust unit tests for dashboard aggregation and business rules.
- Add SQLite repository/use-case tests for task and notification reads and persistent mark-all-read.
- Add or update command/gateway tests where practical.
- Verify empty-key and invalid-key behavior and database initialization without weakening existing SQLCipher checks.
- Run frontend typecheck and tests, plus Rust tests. Report commands and results accurately; do not claim unrun checks passed.

## Constraints

- Do not modify or discard unrelated user changes.
- Do not add insecure key fallbacks, expose secrets, or perform destructive migrations.
- Keep user-facing text in Brazilian Portuguese (`pt-BR`) and code/tests/docs in English.
- Keep the change focused on backend integration and required frontend wiring. Defer unrelated navigation pages, chart-history infrastructure, and visual redesign.

## Completion Report

Report what was implemented, files changed, tests/commands run and results, and any remaining blockers or follow-up work—especially if secure key storage or real chart-history data could not be completed safely.
