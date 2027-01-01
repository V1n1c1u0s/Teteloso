# Scorecard: Pre-Release Security Hardening (`fix/security-hardening-pre-release`)

## Metadata
- **Date:** 2026-12-31
- **Branch / Commit:** `fix/security-hardening-pre-release` (branched off `main` @ `b60fa33`)
- **Scope / PR:** Follow-up hardening for `Task 10` audit findings `SEC-02`, `SEC-03`, `SEC-06`, `SEC-07`, `SEC-08`, `SEC-09`, `SEC-10`, and `SEC-11`
- **Execution Mode:** Scoped Write Pass

## Observed Facts & Verification Commands

| Check | Command | Result |
| --- | --- | --- |
| Rust format | `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | Pass |
| Rust clippy | `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | Pass (0 issues) |
| Rust tests | `cargo test --manifest-path src-tauri/Cargo.toml` | Pass (58 passed, 0 failed, 1 ignored — includes new platform/port navigation, `0o700` dir / symlink rejection, and 64-hex key validation tests) |
| Rust release check | `cargo check --manifest-path src-tauri/Cargo.toml --release` | Pass (254 crates compiled, 49.48s; verifies release-only `app_data_dir` `0o700` hardening and CSP hashing over `src/out/`) |
| Frontend lint (Biome) | `npm --prefix src run lint` | Pass (32 files checked, 0 issues) |
| TS typecheck | `npm --prefix src run typecheck` | Pass |
| TS unit tests (Vitest) | `npm --prefix src test` | Pass (5 files, 32 passed — includes 2 new `isAllowedAppRoute` tests) |
| Frontend build | `npm --prefix src run build` | Pass (8/8 static routes exported; brand assets synced cleanly) |
| Playwright E2E | `npm --prefix src run test:e2e` | Pass (16 passed in 13.7s; run with port-binding permission outside sandbox) |
| Brand SVG eval | `python3 -m unittest discover -s evals/tests -p 'test_brand_svg.py' -v` | Pass (4 passed) |
| npm audit (all deps) | `npm --prefix src audit --audit-level=low` | Pass (0 vulnerabilities; verified during Task 10 pass, no dependency changes made) |
| Rust supply chain (`cargo-deny`) | `check advisories bans sources` (CI job `rust-advisories`) | `bans ok`, `sources ok`; CI flagged `RUSTSEC-2026-0752` in `zbus 5.19.2` → resolved by updating `zbus` & `zbus_macros` to `5.19.3` in `src-tauri/Cargo.lock` (awaiting CI re-run) |

- **Evidence paths:**
  - `RUSTSEC-2026-0752`: `src-tauri/Cargo.lock` (`zbus` & `zbus_macros` `5.19.2` → `5.19.3`)
  - `SEC-02` & `SEC-11` (Rust): `src-tauri/src/lib.rs`
  - `SEC-03`: `src-tauri/src/infrastructure/persistence/encrypted_sqlite.rs`, `src-tauri/src/infrastructure/persistence/repositories.rs`, `src-tauri/src/lib.rs`
  - `SEC-06`: `.github/workflows/ci.yml`, `src-tauri/deny.toml`
  - `SEC-07` & `SEC-08`: `PLANNING/adr/0008-webview-security-ipc-capabilities-and-key-hygiene.md`, `PLANNING/adr/0009-security-threat-model-and-key-recovery.md`
  - `SEC-09`: `src-tauri/src/infrastructure/security/database_key.rs`
  - `SEC-10`: `src/infrastructure/notifications-events.ts`, `src/infrastructure/notifications-events.test.ts`
  - `SEC-11` (CSP): `src-tauri/tauri.conf.json`

## Inferred Causes & Decisions
- **Platform-aware navigation tests (`SEC-02`):** Extracted `is_allowed_navigation_url_for_platform(url, allow_dev_origin, is_windows)` so Unix/macOS CI runs verify both Unix (`tauri://localhost` only, no port) and Windows (`http(s)://tauri.localhost` default port only) policies while rejecting custom ports on all platforms.
- **Creation-time Unix `0o600`/`0o700` without breaking fail-closed behavior (`SEC-03`):** Pre-creating missing DB and `.tmp` files via `OpenOptions::new().write(true).create_new(true).mode(0o600)` closes the umask creation window and rejects racing symlinks atomically; newly created DB files are cleaned up on startup error while existing files (e.g., wrong-key or newer-schema DBs) are never modified or deleted on failure. `ensure_private_directory` tightens pre-existing app-owned directories (`app_data_dir`, `dev/`, `backups/`) to `0o700` without altering shared system parent directories like `/tmp`.
- **Backward-compatible key format enforcement (`SEC-09`):** Verified via `git log` that every version of `teteloso` generated 64 lowercase ASCII hex characters (`32` random bytes), making strict 64-lowercase-hex validation safe for all existing user keychains.
- **CI `cargo-deny` scope (`SEC-06`):** Enabled `check advisories bans sources` (`wildcards = "deny"`, `multiple-versions = "warn"`, `unknown-registry = "deny"`, `unknown-git = "deny"`, crates.io-only) and pinned all 6 GitHub Actions to verified commit SHAs while keeping version comments for Dependabot updates.

## Open Risks & Active Debt
- **P0 pre-`v0.1.0` blocker:** `SEC-01` (macOS Developer ID signing, `hardenedRuntime: true`, Apple Notarization) and manual Linux/Windows OS keyring smoke tests (including Linux without Secret Service, `SEC-07`) remain pending before tagging `v0.1.0`.
- **Deferred P2 UX items:** `SEC-04` (backup passphrase strength/normalization policy) and `SEC-05` (backup rate-limiting/retention and post-migration snapshot cleanup) remain intentionally deferred to a dedicated backup UX pass.

## Next Actions
1. Review, commit, and merge `fix/security-hardening-pre-release` into `main` via PR and verify GitHub Actions CI (including `cargo-deny check advisories bans sources` and SHA-pinned actions).
2. Complete `SEC-01` release signing/notarization and Linux/Windows keyring smoke tests prior to tagging `v0.1.0`.
