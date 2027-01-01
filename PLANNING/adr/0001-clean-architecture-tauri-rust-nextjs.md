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
- *(Resolved in `ADR 0010` / Task 08)* Domain structs originally derived `serde` and `AppState.connection` was `pub`; both were later encapsulated and decoupled so `domain/` and `application/` have zero `serde` dependencies.
- *(Mitigated in `ADR 0010` / Task 08)* Automatic browser fallback to `InMemoryDashboardGateway` eases UI testing and now displays an explicit non-blocking `Modo demonstração` banner in `AppShell` whenever running outside Tauri.
