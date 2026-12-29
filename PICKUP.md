# Session Pickup — teteloso

## Current Status
- **Active Branch:** `feat/data-safety-migrations-backups-and-lint` (branched off `main` at `072b11e` after PR #27 turned all 4 GitHub Actions CI jobs green).
- **Phase:** Completed Wave 2 (`Task 07`: schema downgrade protection, encrypted pre-migration snapshots, `v5` `CHECK` constraints, real encrypted backup/recovery flow, `ADR 0009` threat model, and Biome frontend linting in CI). Ready for PR review; next engineering focus is `Task 08`.

## Recently Completed
- **Task 07 (`feat/data-safety-migrations-backups-and-lint`):** Added fail-closed `UnsupportedSchemaVersion` downgrade guard and encrypted `0600` pre-migration snapshots (`sqlcipher_export`), added migration `v5_task_constraints.sql` with `PRAGMA foreign_key_check`, implemented passphrase-protected encrypted backups (`CreateEncryptedBackup`, `ListBackups`, `SqliteBackupRepository`, `create_encrypted_backup`/`list_backups` IPC + capabilities, and Settings → Backup UI), authored `PLANNING/adr/0009-security-threat-model-and-key-recovery.md`, added `@biomejs/biome` frontend linting (`npm --prefix src run lint`) to `.github/workflows/ci.yml`, and recorded `evals/scorecards/2026-12-29-task-7-data-safety-backups-and-lint.md`.
- **PR #27 (`fix/ci-actions-v7-and-dependabot-groups`):** Upgraded GitHub Actions to `v7`, grouped Dependabot updates, patched `RUSTSEC-2026-0724` (`zbus`), `RUSTSEC-2026-0459` (`rusqlite 0.44`), and `RUSTSEC-2026-0659` (`serde_json 1.0.157`), and tracked `RUSTSEC-2026-0543` (`chrono`) for Task 08.
- *(For earlier milestone history through PR #26, see `PLANNING/CHANGELOG.md`.)*

## Open Risks & Active Debt
- **Task 08 (Medium):** 18 of 20 Tauri commands remain synchronous; `PRAGMA quick_check` runs on every `get_dashboard`; `src-tauri/src/domain/` still derives `serde`; `AppState.connection` is `pub`; `chrono` (`RUSTSEC-2026-0543`) awaits migration to `jiff` alongside UTC timestamps (`v6`); brand SVGs are committed in 3 directories; ~14 MB of raw trace PNGs live in Git.
- **Release readiness (Pre-`v0.1.0`):** In-app restore wizard remains future UX (CLI SQLCipher recovery is documented in `ADR 0009`); Linux/Windows OS keyring smoke tests and macOS Developer ID signing/notarization remain pending before tagging `v0.1.0`.

## Immediate Next Steps
1. Review, commit/push, and merge `feat/data-safety-migrations-backups-and-lint` into `main` via PR.
2. Execute `Task 08` (`prompts/tasks/08-architecture-concurrency-contracts-and-cleanup.md`: async DB execution, cached `quick_check`, Clean Architecture boundaries, split endpoints, UTC timestamps `v6` + `chrono` → `jiff`, single-source SVG assets).
3. Run Linux/Windows OS keyring smoke tests, configure Developer ID macOS signing/notarization, and tag `v0.1.0`.
