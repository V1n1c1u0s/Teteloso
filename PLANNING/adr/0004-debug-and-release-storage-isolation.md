# ADR 0004: Debug and Release Storage and Keyring Isolation

- **Status:** Accepted
- **Date:** 2026-12-28

## Context
During local development (`cargo tauri dev`), running against the same SQLite database and OS keyring entry as an installed release build (`cargo tauri build`) risks leaking test records into production data or corrupting the user's real encrypted database.

## Decision
- Isolate default debug builds (`#[cfg(debug_assertions)]`) into `<app_data_dir>/dev/teteloso-dev.sqlite3` backed by a dedicated OS keyring service (`com.teteloso.desktop.dev` via `DevDatabaseKeyProvider`).
- Keep release builds (`#[cfg(not(debug_assertions))]`) bound exclusively to `<app_data_dir>/teteloso.sqlite3` and `com.teteloso.desktop` (`OsDatabaseKeyProvider`).
- Restrict `TETELOSO_TEST_PROFILE` (and test seed/reset flags) strictly to debug builds and enforce fail-closed canonical path and symlink checks so neither debug nor test profiles can resolve to the production database.

## Consequences
- Running `cargo tauri dev` never reads, mutates, or shares credentials with the installed production app.
- Developers testing release builds start from a clean production database separate from local development fixtures.

## Risks / Trade-offs
- Path and symlink guards in `src-tauri/src/lib.rs` must be kept in sync if the `app_data_dir` layout changes in future releases.
- Separate OS keyring entries (`com.teteloso.desktop.dev` and test profile services) require manual cleanup if a developer wants to wipe local dev credentials completely.
