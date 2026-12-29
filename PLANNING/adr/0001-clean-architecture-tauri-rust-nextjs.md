# ADR 0001: Clean Architecture with Rust (Tauri) and Next.js

- **Status:** Accepted
- **Date:** 2026-11-30

## Context
The **teteloso** desktop productivity application requires a fast, local-first core with strong type safety and clear separation between business rules, local persistence, desktop IPC, and the user interface.

## Decision
Structure the application around **Clean Architecture** across Rust (`src-tauri/src/`) and Next.js/TypeScript (`src/`):
- `domain/` and `application/` remain independent of Tauri commands, UI state, and concrete storage/telemetry implementations.
- `infrastructure/` implements encrypted SQLite persistence, backup/health telemetry, and external adapters.
- `interfaces/` exposes thin Tauri command handlers (`#[tauri::command]`) delegating to application use cases.
- Frontend code consumes typed DTOs and abstractions with an automatic in-memory fallback when running outside the Tauri runtime.

## Consequences
- Business rules can be unit-tested in isolation without spinning up Tauri or a real database.
- UI and transport changes are isolated from domain logic, at the cost of extra mapping layers between boundaries.

## Risks / Trade-offs
- Additional DTO and gateway boilerplate increases change touchpoints when contracts evolve.
- Until Task 08 completes, domain structs still derive `serde` and `AppState.connection` remains `pub`, requiring discipline to avoid leaking transport or SQLite concerns into `domain/`.
- Automatic browser fallback to `InMemoryDashboardGateway` eases UI testing but risks silent unpersisted sessions if Tauri runtime detection ever fails (mitigation tracked in Task 08).