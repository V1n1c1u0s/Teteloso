# Scorecard: Task 07 — Data Safety (Schema Guards, `v5` Constraints, Encrypted Backups, Threat Model & Frontend Lint)

## Metadata
- **Date:** 2026-12-29
- **Branch / Commit:** `feat/data-safety-migrations-backups-and-lint` (branched off `main` @ `072b11e`)
- **Scope / PR:** Task 07 (`S5` fail-closed downgrade guard + encrypted pre-migration snapshots, `S11` migration `v5` `CHECK` constraints, `A10` Option A passphrase-protected encrypted backups, `S7` `ADR 0009` threat model & recovery, and `S12` Biome frontend linting in CI)
- **Execution Mode:** Scoped Write Pass

## Observed Facts & Verification Commands

| Check | Command | Result |
| --- | --- | --- |
| Rust format | `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | Pass |
| Rust clippy | `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | Pass (0 issues) |
| Rust tests | `cargo test --manifest-path src-tauri/Cargo.toml` | Pass (50 passed, 1 ignored — includes new tests for schema downgrade rejection, `v1`–`v4` → `v5` upgrade + encrypted `0600` pre-migration snapshot + `PRAGMA foreign_key_check`, `v5` `CHECK` constraints, and encrypted backup/recovery) |
| Rust release check | `cargo check --manifest-path src-tauri/Cargo.toml --release` | Pass (41.50s) |
| Rust advisories | `cargo deny check advisories` | `UNVERIFIED` locally (`cargo-deny` not installed locally; enforced on PR via `.github/workflows/ci.yml`) |
| Frontend lint | `npm --prefix src run lint` (`@biomejs/biome 2.6.12`) | Pass (30 files checked in 33ms, 0 errors, 0 warnings) |
| TS typecheck | `npm --prefix src run typecheck` | Pass |
| TS unit tests | `npm --prefix src test` | Pass (4 files, 28 tests passed — includes new backup passphrase validation & telemetry tests in both gateways) |
| Frontend build | `npm --prefix src run build` | Pass (9/9 static routes exported) |
| Frontend audit | `npm --prefix src audit --omit=dev --audit-level=moderate` | Pass (0 vulnerabilities) |
| Playwright E2E | `npm --prefix src run test:e2e` | Pass (14 passed in 16.5s) |
| Brand SVG eval | `python3 -m unittest discover -s evals/tests -p 'test_brand_svg.py' -v` | Pass (3 passed) |
| Config syntax | `ruby -ryaml` (`.github/workflows/ci.yml`) + JSON check (`src-tauri/capabilities/main.json`: 22 permissions) | Pass |

- **Evidence paths:**
  - `src-tauri/src/infrastructure/persistence/migrations/v5_task_constraints.sql`
  - `src-tauri/src/infrastructure/persistence/encrypted_sqlite.rs`
  - `src-tauri/src/infrastructure/persistence/repositories.rs`
  - `src-tauri/src/domain/value_objects.rs`, `src-tauri/src/application/ports.rs`, `src-tauri/src/application/use_cases.rs`
  - `src-tauri/src/interfaces/{state,dto,commands}.rs`, `src-tauri/src/lib.rs`, `src-tauri/build.rs`, `src-tauri/capabilities/main.json`
  - `src/domain/dashboard-dto.ts`, `src/application/ports/dashboard-gateway.ts`, `src/infrastructure/{tauri,in-memory}-dashboard-gateway*.ts`, `src/presentation/components/secondary-screens.tsx`, `src/app/styles.css`
  - `src/biome.json`, `src/package.json`, `src/package-lock.json`, `.github/workflows/ci.yml`
  - `PLANNING/adr/0009-security-threat-model-and-key-recovery.md`

## Inferred Causes & Decisions
- **Safe `v5` table rebuild without FK cascades:** Rebuilding `tasks` under `PRAGMA foreign_keys = ON` would fail or cascade-delete `task_tags` and `task_history`. `EncryptedDatabase::migrate` follows SQLite's documented table-rebuild pattern (`PRAGMA foreign_keys = OFF` outside the transaction, rebuild + copy + drop + rename + re-index + mandatory `PRAGMA foreign_key_check` returning 0 rows before commit, and guaranteed `PRAGMA foreign_keys = ON` afterwards).
- **Encrypted backup Option A over Option B:** Implemented real passphrase-protected backups via `sqlcipher_export` (reusing the same atomic `.tmp` + `0o600` export helper used by pre-migration snapshots) into `<db_parent>/backups/` (preserving `ADR 0004` dev/release/test isolation). Passphrases are wrapped in `Zeroizing<String>` on IPC entry and never logged or stored.
- **Biome (`@biomejs/biome`) for frontend linting:** Added only 2 packages with 0 vulnerabilities and runs in ~35ms in CI; fixed 3 real lint issues (`forEach` return in `in-memory-dashboard-gateway.ts`, missing `type="button"` and invalid `aria-label` on `<i>` in `secondary-screens.tsx`) while documenting Next.js static-export / dialog exceptions in `src/biome.json`.

## Open Risks & Active Debt
- **Guided in-app restore UI:** Recovery from an encrypted backup currently follows the SQLCipher CLI procedure documented in `ADR 0009`; an interactive in-app restore wizard remains a future enhancement.
- **Cross-platform keyring & release signing (`UNVERIFIED`):** Linux and Windows OS keyring smoke tests and macOS Developer ID signing + Hardened Runtime + Apple Notarization remain required before tagging `v0.1.0`.
- **Remaining roadmap wave:** `Task 08` (offloading remaining 18 sync Tauri commands, caching `PRAGMA quick_check`, removing `serde` from `domain/`, encapsulating `AppState`, UTC timestamps `v6` + migrating `chrono` → `jiff`, single-source SVG assets, and trace PNG binary hygiene).

## Next Actions
1. Review, commit, and push `feat/data-safety-migrations-backups-and-lint` and merge via PR into `main`.
2. Start `Task 08` on a fresh branch off `main`.
