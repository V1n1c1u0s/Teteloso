# ADR 0010: Async Command Concurrency, UTC (`jiff`) Timestamps, Pure Domain Boundaries, and Single-Source Assets

- **Status:** Accepted
- **Date:** 2026-12-29

## Context
Following security hardening (`Task 06`) and data-safety protections (`Task 07`), several architectural and maintainability gaps remained (`Task 08`): 18 of 20 Tauri IPC commands executed synchronously on the UI thread against a `std::sync::Mutex<Connection>` (risking UI stalls and permanent mutex poisoning), `PRAGMA quick_check` ran on every `get_dashboard` fetch, `AppState.connection` was `pub`, `src-tauri/src/domain/` derived `serde`, `CalendarEvent` reused `InvalidTask*` domain errors, timestamps were stored as timezone-naive local strings via the unmaintained `chrono` crate (`RUSTSEC-2026-0543`), `overdue` was persisted as stale state, browser demo fallback gave no visual warning, and brand SVGs were committed in three separate directories.

## Decision
- **Async IPC & Non-Poisoning Locking (`A1`, `A2`, `A4`):** Convert all 24 Tauri commands in `src-tauri/src/interfaces/commands.rs` to `async fn` offloading SQLite work via `tauri::async_runtime::spawn_blocking`. Replace `std::sync::Mutex` with `parking_lot::Mutex` to prevent permanent lock poisoning. Cache `PRAGMA quick_check` in `HealthCheckCache` (5-minute TTL, primed at startup) while still reading live `backups` timestamps.
- **Clean Architecture Boundaries & Split Endpoints (`A3`, `A5`, `A9`):** Make `AppState` fields private and expose repository/provider factories. Remove all `serde` derives from `src-tauri/src/domain/` and `src-tauri/src/application/`, centralizing wire DTOs (`TaskStatusDto`, `TaskPriorityDto`, `SeverityDto`, `PerformancePointDto`) in `src-tauri/src/interfaces/dto.rs`. Add event-specific `DomainError` variants (`InvalidEventTitle`, `InvalidEventCategory`, `InvalidEventDescription`) and expose focused screen endpoints (`list_tasks`, `list_calendar_events`, `list_notifications`, `get_reports_summary`) alongside `get_dashboard` (declared in `build.rs` and `capabilities/main.json`).
- **UTC RFC 3339 Timestamps, Dynamic `overdue`, Migration `v6`, and `chrono` → `jiff` (`A7`, `A8`):** Replace `chrono` with `jiff` (`1.x`), eliminating the `RUSTSEC-2026-0543` advisory ignore from `src-tauri/deny.toml` (`ignore = []`). Normalize persisted timestamps to UTC RFC 3339 (`YYYY-MM-DDTHH:MM:SSZ`) via `domain/time.rs` and idempotent migration `v6` (preceded by an encrypted `0600` pre-migration snapshot). Persist only non-derived task base statuses (`not_started` / `in_progress` / `completed`) and compute `TaskStatus::Overdue` dynamically on read via `Task::effective_status_at(now)`.
- **Explicit Demo Mode & Single-Source Brand Assets (`A6`, `A11`, `A12`):** Surface a non-blocking `pt-BR` demo banner (`Modo demonstração`) in `AppShell` whenever running outside Tauri (`isBrowserDemoMode()`). Consolidate committed runtime brand SVGs to `public/assets/brand/` only, syncing into ignored `src/public/assets/brand/` automatically via `infra/brand/sync-public-assets.mjs` wired to `predev`/`prebuild`, and validate canonical + synced parity in `evals/tests/test_brand_svg.py`.

## Consequences
- Database reads/writes no longer block the Tauri UI thread, `PRAGMA quick_check` overhead scales `O(1)` across dashboard refreshes, and `src-tauri/deny.toml` runs with zero ignored advisories (`ignore = []`).
- Tasks transition to `overdue` deterministically as UTC time advances without requiring database writes, and legacy naive databases upgrade cleanly to `v6` with an encrypted backup snapshot.
- Brand SVG drift across three directories is eliminated while keeping `README.md` previews and Next.js/Tauri runtime assets intact.

## Risks / Trade-offs
- `jiff` relies on the host system timezone (`TimeZone::system()`) during migration `v6` to convert legacy naive local timestamps to UTC; databases migrated on a machine in a different timezone than where legacy records were written would shift those historical records by the offset difference.
- `get_dashboard` remains available for initial shell hydration and global search alongside the four focused endpoints; individual secondary screens can progressively switch to incremental fetches as dataset sizes grow.
- Adding `jiff` introduces `jiff-tzdb` into the dependency graph; Dependabot and `cargo-deny` continue monitoring all transitive crates automatically.
