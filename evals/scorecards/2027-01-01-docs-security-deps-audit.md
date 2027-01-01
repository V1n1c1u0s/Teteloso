# Scorecard: Full-Repo Documentation, Security & Modern Dependencies Audit + P1 Remediation

## Metadata
- **Date:** 2027-01-01
- **Branch / Commit:** `fix/audit-docs-security-and-ci` (branched off `main` @ `0d219bb`, post PR #40)
- **Scope / PR:** Full-repo documentation consistency audit (43/43 tracked `.md` files), 7-surface code/FFI/CI security audit (13/13 `unsafe` items), modern stable dependency & anti-slop duplicate-crate audit, and P1 remediations (`[SEC-02]`–`[SEC-05]`, `[DEP-01]`–`[DEP-04]`, `[DOC-01]`–`[DOC-12]`)
- **Execution Mode:** Read-Only Audit → Scoped Write Pass (P0 items intentionally deferred)

## Observed Facts & Verification Commands

| Check | Command | Result |
| --- | --- | --- |
| Rust format | `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | Pass |
| Rust clippy | `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | Pass (0 issues) |
| Rust tests | `cargo test --manifest-path src-tauri/Cargo.toml` | Pass (66 passed, 0 failed, 1 ignored — includes 5 new security regression tests for atomic backup cooldown concurrency, failed-row cooldown isolation, `BackupSlotGuard` RAII release, sanitized `KeySetupFailed`, and sidecar symlink permission safety) |
| Rust release check | `cargo check --manifest-path src-tauri/Cargo.toml --release` | Pass (43.04s) |
| Rust supply chain (`cargo-deny`) | `cargo deny --manifest-path src-tauri/Cargo.toml --config src-tauri/deny.toml check advisories bans sources` | `UNVERIFIED` (`cargo-deny` binary not installed locally; enforced in GitHub Actions `rust-advisories` job) |
| Frontend lint (Biome) | `npm --prefix src run lint` | Pass (34 files checked, 0 issues) |
| TS typecheck | `npm --prefix src run typecheck` | Pass |
| TS unit tests | `npm --prefix src test` | Pass (6 files, 34 passed) |
| Frontend build | `npm --prefix src run build` | Pass (8/8 static routes exported + 3 SVGs / 2 WebP synced) |
| npm audit | `npm --prefix src audit --audit-level=low` | Pass (0 vulnerabilities) |
| E2E / Visual | `npm --prefix src run test:e2e` | Pass (16 passed in 14.6s; run with local port-binding outside sandbox) |
| Brand SVG eval | `python3 -m unittest discover -s evals/tests -p 'test_brand_svg.py' -v` | Pass (4 passed) |

- **Evidence paths:**
  - **Security fixes (`[SEC-02]`–`[SEC-05]`):** `src-tauri/src/application/ports.rs`, `src-tauri/src/application/use_cases.rs`, `src-tauri/src/interfaces/state.rs`, `src-tauri/src/interfaces/commands.rs`, `src-tauri/src/infrastructure/persistence/repositories.rs`, `src-tauri/src/infrastructure/persistence/encrypted_sqlite.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/infrastructure/notifications/native_notifier.rs`
  - **CI, toolchain & dependency updates (`[DEP-01]`–`[DEP-04]`, `[SEC-06]`):** `.github/workflows/ci.yml`, `src-tauri/deny.toml`, `src-tauri/Cargo.lock`, `src/package.json`, `src/package-lock.json`
  - **Documentation & ADR sync (`[DOC-01]`–`[DOC-12]`):** `PICKUP.md`, `PLANNING/RELEASE.md`, `PLANNING/PLAN.md`, `PLANNING/BACKLOG.md`, `PLANNING/CHANGELOG.md`, `PLANNING/adr/README.md`, `PLANNING/adr/0005-native-macos-notifications-and-ad-hoc-bundle-signing.md`, `PLANNING/adr/0006-macos-menu-bar-background-lifecycle-and-transparent-dock-icon.md`, `PLANNING/adr/0008-webview-security-ipc-capabilities-and-key-hygiene.md`, `PLANNING/adr/0009-security-threat-model-and-key-recovery.md`, `prompts/system/teteloso-architect.md`, `DEPENDENCIES.md`, `README.md`, `infra/simulation/README.md`, `evals/scorecards/scorecard-template.md`

## Inferred Causes & Decisions
- **Atomic backup cooldown enforcement (`[SEC-02]`):** Previously `CreateEncryptedBackup::execute_at` read `list_backups()` (`LIMIT 10`), released the SQLite mutex, and then exported—leaving a TOCTOU window for concurrent `spawn_blocking` IPC calls and allowing 10 `'failed'` rows to push the latest `'completed'` row out of `LIMIT 10`. Combining an RAII `BackupSlotGuard` on `AppState` (checked before entering `spawn_blocking`) with an in-lock `SELECT completed_at FROM backups WHERE status = 'completed' ORDER BY datetime(completed_at) DESC, rowid DESC LIMIT 1` check in `SqliteBackupRepository::create_encrypted_backup` eliminates both the concurrency race and failed-row eviction while preserving Clean Architecture boundaries.
- **SQLCipher key zeroization & error sanitization (`[SEC-03]`):** `rusqlite::Connection::pragma_update` allocated an unzeroized heap `Sql(String)` and propagated raw `SqlInputError`. Formatting `PRAGMA key = '...';` into a pre-allocated `Zeroizing<String>` inside `apply_sqlcipher_key` and mapping errors to `DatabaseError::KeySetupFailed` (plus moving `Zeroizing::new(passphrase)` to line 1 of `create_encrypted_backup`) closes the heap-remnant and stderr-leak surfaces while preserving full backward compatibility with existing encrypted databases.
- **Symlink-safe sidecar permissions & FFI panic boundaries (`[SEC-04]`, `[SEC-05]`):** `prepare_database_file` now rejects symlinked `-journal`/`-wal`/`-shm` sidecars and `restrict_database_file_permissions` guards `fs::set_permissions` with `symlink_metadata`, preventing `chmod 0600` from following symlinks. Wrapping macOS `application_should_terminate` and `did_receive_notification_response` callbacks in `std::panic::catch_unwind` prevents Rust panics from unwinding across Objective-C frames.
- **CI pinning & modern stable dependencies (`[DEP-01]`–`[DEP-04]`):** Replaced the rebased `dtolnay/rust-toolchain` `# stable` SHA (GC breakage risk) with verified `master` SHA `d915a31d3cb64096b97269d1c7dd6373c82e7d31` + `toolchain: stable`, added `cargo check --release` to CI (`[SEC-06]`/`[DOC-03]`), moved CI to Node 26 Active LTS (`engines.node: ">=24.0.0"`, eliminating Node 22 EOL and `@types/node@26` skew) and Python 3.14, and updated compatible stable minor/patch packages (`jiff 1.2.0`, `thiserror 2.0.31`, `@fontsource/inter 6.0.3`, plus 10 transitive Cargo patches). Confirmed `tauri 3` (`alpha`), `tauri-plugin-* 3` (`alpha`), and `keyring 5` (`beta`) are prereleases and correctly avoided; confirmed `zbus` (`5.19.3` + `6.12.0`, Linux/BSD-only) and `overrides.postcss` are legitimate upstream technical constraints (not AI slop), and documented the intentional `parking_lot 0.13` direct major tradeoff in `src-tauri/deny.toml`.

## Open Risks & Active Debt
- **Deferred `P0` pre-`v0.1.0` blockers:** macOS Developer ID signing + `hardenedRuntime: true` + Apple Notarization (`[SEC-01]`) and manual Windows/Linux OS keyring smoke tests (`[SEC-08]`).
- **CI platform coverage (`[DEP-05]` / `[SEC-06]`):** `rust` CI still runs on `ubuntu-latest` only; macOS `objc2*`/`block2` FFI code is verified locally on macOS rather than in a `macos-latest` CI job.
- **Duplicate transitive `zbus` (`5.x` + `6.x`):** Tracked in `src-tauri/deny.toml`, `PLANNING/BACKLOG.md`, and `PICKUP.md` until upstream Tauri plugins and `keyring` migrate to `zbus 6`.
- **Minor Unicode validator edge case (`[SEC-07]`):** Negligible UX difference on exotic Unicode characters (`ª`, `º`, `\uFEFF`) between Rust `char::is_lowercase`/`is_uppercase` and TS `\p{Ll}`/`\p{Lu}`; Rust remains authoritative.

## Next Actions
1. Review, commit, push, and merge `fix/audit-docs-security-and-ci` into `main` via PR (confirming GitHub Actions `rust-advisories` `cargo-deny` and new `cargo check --release` + Node 26 + Python 3.14 CI jobs pass).
2. Execute the deferred `P0` pre-`v0.1.0` checklist in `PLANNING/RELEASE.md` (`[SEC-01]` signing/notarization + `[SEC-08]` Linux/Windows keyring smoke tests + `v5` → `v6` upgrade check) before tagging `v0.1.0`.
