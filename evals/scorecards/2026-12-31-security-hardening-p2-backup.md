# Scorecard: Task 10 P2 Security Hardening — Backup Policy, Retention & Snapshot Cleanup

## Metadata
- **Date:** 2026-12-31
- **Branch / Commit:** `fix/security-hardening-p2-backup` (branched off `main` @ `f5f4a4e`, post PR #37)
- **Scope / PR:** Remaining `Task 10` P2 security findings (`SEC-04`, `SEC-05`) and tracked transitive `zbus` consolidation debt
- **Execution Mode:** Scoped Write Pass

## Observed Facts & Verification Commands

| Check | Command | Result |
| --- | --- | --- |
| Rust format | `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | Pass |
| Rust clippy | `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | Pass (0 issues) |
| Rust tests | `cargo test --manifest-path src-tauri/Cargo.toml` | Pass (61 passed, 0 failed, 1 ignored — includes new passphrase diversity/whitespace, 60s backup cooldown + retention pruning, SQLCipher 4 `PRAGMA kdf_iter >= 256_000`, and next-boot pre-migration snapshot cleanup tests) |
| Rust release check | `cargo check --manifest-path src-tauri/Cargo.toml --release` | Pass (1.54s) |
| Frontend lint (Biome) | `npm --prefix src run lint` | Pass (34 files checked, 0 issues) |
| TS typecheck | `npm --prefix src run typecheck` | Pass |
| TS unit tests (Vitest) | `npm --prefix src test` | Pass (6 files, 34 passed — includes new `src/domain/backup-passphrase.test.ts` and cooldown assertions in `in-memory-dashboard-gateway.test.ts`) |
| Frontend build | `npm --prefix src run build` | Pass (8/8 static routes exported) |
| Playwright E2E | `npm --prefix src run test:e2e` | Pass (16 passed in 14.0s; run with local port-binding permission outside sandbox) |
| Brand SVG eval | `python3 -m unittest discover -s evals/tests -p 'test_brand_svg.py' -v` | Pass (4 passed) |

- **Evidence paths:**
  - `SEC-04`: `src-tauri/src/domain/value_objects.rs`, `src-tauri/src/application/use_cases.rs`, `src-tauri/src/interfaces/dto.rs`, `src/domain/backup-passphrase.ts`, `src/domain/backup-passphrase.test.ts`, `src/infrastructure/in-memory-dashboard-gateway.ts`, `src/infrastructure/in-memory-dashboard-gateway.test.ts`, `src/presentation/components/secondary-screens.tsx`
  - `SEC-05`: `src-tauri/src/application/use_cases.rs`, `src-tauri/src/interfaces/state.rs`, `src-tauri/src/interfaces/commands.rs`, `src-tauri/src/interfaces/dto.rs`, `src-tauri/src/infrastructure/persistence/repositories.rs`, `src-tauri/src/infrastructure/persistence/encrypted_sqlite.rs`, `src/presentation/components/secondary-screens.tsx`, `PLANNING/adr/0009-security-threat-model-and-key-recovery.md`
  - `zbus` consolidation tracking: `src-tauri/deny.toml`, `PICKUP.md`, `PLANNING/BACKLOG.md`, `PLANNING/PLAN.md`, `PLANNING/CHANGELOG.md`

## Inferred Causes & Decisions
- **Exact passphrase parity without silent mutation (`SEC-04`):** Rejecting leading/trailing whitespace instead of trimming silently guarantees the passphrase typed by the user matches the exact key passed to `sqlcipher_export` and later used with CLI `sqlcipher`. Both Rust (`chars().count()`) and TypeScript (`Array.from(passphrase).length` + Unicode regex `\p{Cc}`/`\p{Ll}`/`\p{Lu}`) enforce identical rules (12–128 Unicode scalar characters, >= 6 distinct chars, and >= 4 words or >= 2 character classes), keeping 100% compatibility with offline SQLCipher 4 recovery (`PRAGMA kdf_iter` verified `>= 256_000`).
- **Two-launch rollback safety for pre-migration snapshots (`SEC-05`):** Deleting `.pre-vN.sqlite3.bak` only on a *subsequent* `EncryptedDatabase::open` when `user_version == LATEST_SCHEMA_VERSION` and `PRAGMA quick_check == "ok"` preserves full rollback safety during the upgrade launch while eliminating indefinite data remanence afterwards, without following symlinks (`symlink_metadata`).
- **Deterministic cooldown & retention (`SEC-05`):** Enforcing the 60s backup cooldown via the persisted `backups` table (`now: Timestamp`) avoids flaky timer tests and survives app restarts; `SqliteBackupRepository` prunes both disk files (safe basenames, regular files only) and history rows beyond `MAX_RETAINED_BACKUPS = 10`. `send_test_notification` enforces a 5s cooldown in `AppState`.
- **Duplicate transitive `zbus` tracking:** `src-tauri/Cargo.lock` currently requires both `zbus 5.19.3` (`tauri-plugin-notification`, `tauri-plugin-opener`, `keyring 4.2.0` → `secret-service 5.2.0`) and `zbus 6.12.0` (`notify-rust 4.19.1`). Documented in `PICKUP.md`, `PLANNING/BACKLOG.md`, and `src-tauri/deny.toml` (`multiple-versions = "warn"`) for future consolidation onto a single modern stable `zbus` major once upstream crates migrate.

## Open Risks & Active Debt
- **P0 pre-`v0.1.0` blocker:** `SEC-01` (macOS Developer ID signing, `hardenedRuntime: true`, Apple Notarization) and manual Linux/Windows OS keyring smoke tests (`SEC-07`, including Linux without Secret Service).
- **Duplicate transitive `zbus` (`5.x` + `6.x`):** Pending upstream Tauri plugin and `secret-service`/`keyring` migration to `zbus 6` (tracked in `PLANNING/BACKLOG.md`, `PICKUP.md`, and `src-tauri/deny.toml`).
- **Local Git remote URL:** Local `origin` still points to `Teteloso-sha256.git` instead of `Teteloso.git`.

## Next Actions
1. Review, commit, push, and merge `fix/security-hardening-p2-backup` into `main` via PR.
2. Execute `v5` → `v6` desktop smoke tests (`cargo tauri dev` / `cargo tauri build`), Linux/Windows keyring smoke tests, and macOS Developer ID signing/notarization (`SEC-01`) before tagging `v0.1.0`.
3. Re-audit `cargo tree --manifest-path src-tauri/Cargo.toml -i zbus` periodically and collapse duplicate `zbus` versions to a single modern stable release as soon as upstream crates support it.
