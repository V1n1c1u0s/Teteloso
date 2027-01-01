# Scorecard: Task 10 — Pre-Release Security Audit (Read-Only)

## Metadata
- **Date:** 2026-12-31
- **Branch / Commit:** `main` @ `b60fa33`
- **Scope / PR:** Task 10 (`prompts/tasks/10-security-audit-pre-release.md`) — full-coverage read-only security audit across all 7 attack surfaces and ADRs `0004`, `0008`, `0009`, `0010`
- **Execution Mode:** Read-Only Audit

## Observed Facts & Verification Commands

| Check | Command | Result |
| --- | --- | --- |
| Rust format | `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | Pass |
| Rust clippy | `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | Pass (0 issues) |
| Rust tests | `cargo test --manifest-path src-tauri/Cargo.toml` | Pass (56 passed, 0 failed, 1 ignored) |
| Frontend lint (Biome) | `npm --prefix src run lint` | Pass (31 files checked, 0 issues) |
| TS typecheck | `npm --prefix src run typecheck` | Pass |
| TS unit tests (Vitest) | `npm --prefix src test` | Pass (4 files, 30 passed) |
| npm audit (production) | `npm --prefix src audit --omit=dev --audit-level=moderate` | Pass (0 vulnerabilities; run with network approval outside sandbox) |
| npm audit (all deps) | `npm --prefix src audit --audit-level=low` | Pass (0 vulnerabilities; run with network approval outside sandbox) |
| Rust advisories (`cargo-deny` / `cargo-audit`) | — | `UNVERIFIED` (`cargo-deny` and `cargo-audit` binaries are not installed locally; `.github/workflows/ci.yml` runs `cargo-deny check advisories` on CI) |
| Playwright E2E / production bundle build | — | `UNVERIFIED` (out of scope for this read-only audit pass) |
| Brand SVG eval | — | `UNVERIFIED` (not re-run in this audit pass) |
| Linux / Windows OS keyring smoke tests | — | `UNVERIFIED` (requires manual execution on target OSes) |

- **Evidence paths:**
  - WebView / IPC / CSP / Capabilities: `src-tauri/tauri.conf.json`, `src-tauri/capabilities/main.json`, `src-tauri/build.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/interfaces/{commands,dto,state}.rs`
  - Crypto / Keyring / SQLCipher / Backups / Migrations: `src-tauri/src/infrastructure/security/database_key.rs`, `src-tauri/src/infrastructure/persistence/{encrypted_sqlite,repositories,mod}.rs`, `src-tauri/src/infrastructure/persistence/migrations/v5_task_constraints.sql`, `src-tauri/src/application/use_cases.rs`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`
  - Native macOS FFI & Packaging: `src-tauri/src/infrastructure/notifications/native_notifier.rs`, `src-tauri/src/lib.rs`, `src-tauri/scripts/sign-and-run.sh`, `macos-signing-and-notarization-notes.md`
  - Frontend & Dev Server: `src/package.json`, `src/next.config.mjs`, `src/app/layout.tsx`, `src/domain/local-preferences.ts`, `src/infrastructure/{tauri-dashboard-gateway,dashboard-gateway-factory,notifications-events}.ts`, `src/presentation/components/{app-data-provider,app-shell,secondary-screens}.tsx`
  - Supply Chain, `infra/` & CI: `.github/workflows/ci.yml`, `.github/dependabot.yml`, `src-tauri/deny.toml`, `infra/brand/*.{mjs,py}`, `src/scripts/compare-reference-screens.mjs`

### Security Findings Summary
- **Overall posture:** Solid for a local-first desktop app — **0 Critical, 0 High, 1 Medium, 5 Low, 5 Informational**.
- **Release `v0.1.0` blocker:** `SEC-01` (already tracked in `ADR 0009` and `PICKUP.md`).

| ID | Severity | CWE | Location | Summary | ADR Drift |
| --- | --- | --- | --- | --- | --- |
| `SEC-01` | Medium | CWE-693 | `src-tauri/tauri.conf.json:L44-L47` | macOS bundle uses ad-hoc signing (`"signingIdentity": "-"`) and `"hardenedRuntime": false`, allowing same-user dylib injection/debugging and causing `CDHash` Keychain re-prompts on rebuild. | None (documented `ADR 0009 §4` blocker) |
| `SEC-02` | Low | CWE-601 / CWE-940 | `src-tauri/src/lib.rs:L445-L461` | `is_allowed_navigation_url` permits `http(s)://tauri.localhost` on any port and on non-Windows OSes, allowing navigation to a local listener on loopback (in-window phishing, though no IPC access). | Partial drift from `ADR 0008 (S4)` |
| `SEC-03` | Low | CWE-732 / CWE-367 / CWE-59 | `src-tauri/src/infrastructure/persistence/encrypted_sqlite.rs:L63-L70`, `L317-L346`, `L377-L386`; `src-tauri/src/lib.rs:L473` | DB and `.tmp` backup/snapshot files are created with process default umask before `chmod 0600`; `temp_path.exists()` follows symlinks (dangling symlink risk); pre-existing `app_data_dir`/`dev/` dirs keep `0755`. | Partial drift from `ADR 0008 (S9)` & `ADR 0009` |
| `SEC-04` | Low | CWE-521 | `src-tauri/src/application/use_cases.rs:L37-L45`; `src/presentation/components/secondary-screens.tsx:L672` | Backup passphrase validates `trim().chars().count() >= 12` (frontend uses UTF-16 `.length`) without entropy checks and passes the untrimmed string to `sqlcipher_export`. | None |
| `SEC-05` | Low | CWE-400 / CWE-212 | `src-tauri/src/interfaces/commands.rs:L71-L87`; `repositories.rs:L542-L595`; `encrypted_sqlite.rs:L276-L287` | No rate limit or retention pruning for encrypted backups and `.pre-vN.sqlite3.bak` migration snapshots (disk growth and long-lived encrypted copies of deleted records). | None |
| `SEC-06` | Low | CWE-829 / CWE-1357 | `.github/workflows/ci.yml:L21-L79`, `L32`, `L70` | GitHub Actions pinned to mutable tags (`@v7`, `@v2`, `@stable`) instead of commit SHAs; `cargo-deny` only runs `check advisories`; `npm audit --omit=dev` skips build-executed devDependencies (`sharp`, `vite`). | None |
| `SEC-07` | Info | — | `PLANNING/adr/0009-security-threat-model-and-key-recovery.md:L20-L22` vs. `src-tauri/Cargo.toml:L18` | `ADR 0009` still references `keyring 3` features (`apple-native`, `linux-native-sync-persistent` + `crypto-rust`). Resolved `keyring 4.2.0` default `v1` uses `zbus-secret-service-keyring-store` on Linux with no `linux-keyutils` fallback (fails closed with `NoDefaultStore` if Secret Service is absent). | Doc drift in `ADR 0009` (`DEPENDENCIES.md` is accurate) |
| `SEC-08` | Info | — | `PLANNING/adr/0008-webview-security-ipc-capabilities-and-key-hygiene.md:L12` | `ADR 0008` still states "18 commands"; codebase has 24 commands cleanly synchronized across `generate_handler!`, `build.rs`, and `capabilities/main.json`. | Doc drift in `ADR 0008` |
| `SEC-09` | Info | — | `src-tauri/src/infrastructure/security/database_key.rs:L161`, `L176` | Stored keyring key is only checked for non-empty whitespace rather than validating 64 lowercase hex characters before passing to SQLCipher. | None |
| `SEC-10` | Info | — | `src/infrastructure/notifications-events.ts:L30` | `navigate-route` listener accepts any string starting with `/` (including `//host`); currently mitigated because WebView lacks `core:event:allow-emit` and navigation guard blocks external hosts. | None |
| `SEC-11` | Info | — | `src-tauri/src/lib.rs:L341`; `src-tauri/tauri.conf.json:L29` | Return value of `class_addMethod` is ignored (silent failure if tao's delegate already defines `applicationShouldTerminate:`); CSP `img-src` still lists unused `asset:` and `http://asset.localhost`. | None |

### Controls Matrix
- **PASS:** Least-privilege `capabilities/main.json` (`windows: ["main"]`, 24 `allow-*` + `listen`/`unlisten`, no plugin permissions exposed to WebView); 24/24 command manifest sync; default `OnNewWindow::Deny` (`tauri-utils 2.11.1`); local-origin IPC enforcement (`tauri 2.13.1`); hardened CSP (`script-src 'self'`, `base-uri`/`form-action`/`frame-ancestors`/`object-src 'none'`); release-only `Object.freeze(Object.prototype)`; exact allowlist in `open_external_url`; 256-bit `getrandom` key in `Zeroizing` with immediate `drop` after open; debug/release/test isolation (`ADR 0004`); plaintext and wrong-key rejection; fail-closed schema downgrade guard + encrypted pre-migration snapshots; parameterized `ATTACH ... KEY` + `sqlcipher_export`; parameterized SQL across repositories; backend input bounds (including `days.clamp(1, 365)`); sanitized `CommandErrorDto`; reviewed `unsafe` macOS FFI blocks (null checks, `Q@:@` ABI, `C-unwind`, main-thread assertions); XSS-free frontend + runtime `parseLocalPreferences`; loopback dev server (`127.0.0.1`); safe subprocess lists in `infra/`; zero tracked secrets/DBs in `git ls-files`.
- **PARTIAL:** Navigation guard (`SEC-02`), Unix `0700`/`0600` creation semantics (`SEC-03`), CI supply-chain pinning and audit scope (`SEC-06`).
- **FAIL (known pre-release):** macOS Developer ID signing, Hardened Runtime, and notarization (`SEC-01`).
- **UNVERIFIED:** `cargo-deny`/`cargo-audit` locally, Playwright E2E/bundle build in this pass, and Linux/Windows OS keyring smoke tests.

## Inferred Causes & Decisions
- **Impact bounding on `SEC-02`:** Direct inspection of resolved `tauri 2.13.1` (`webview/mod.rs:2106`, `is_local_url`) confirmed Tauri only grants IPC access to the exact configured app protocol scheme (`tauri://localhost` on macOS/Linux). Allowing `http(s)://tauri.localhost:<port>` therefore cannot escalate into IPC invocation, bounding severity to `Low` (in-window phishing only).
- **Window creation safety:** Direct inspection of `tauri-utils 2.11.1` (`config.rs:2250`) confirmed `OnNewWindow::default()` is `Deny`, preventing `window.open` popups from creating unmanaged WebViews.
- **Linux keyring behavior after `keyring 4.2.0` upgrade (`SEC-07`):** Inspecting `keyring-4.2.0/src/v1.rs` showed the default `v1` feature enables `zbus-secret-service-keyring-store` on non-macOS Unix without `linux-keyutils`. On minimal Linux environments without a running Secret Service daemon, startup fails closed (`NoDefaultStore`), which is safe from plaintext fallback but must be covered during cross-platform release smoke testing.
- **Read-only discipline preserved:** Application code (`src/`, `src-tauri/`, `infra/`, `.github/`) remained untouched during this audit.

## Open Risks & Active Debt
- **Pre-`v0.1.0` macOS release signing (`SEC-01`):** Public distribution requires Developer ID signing, `hardenedRuntime: true` with minimal entitlements, and Apple Notarization via protected CI environment secrets.
- **Cross-platform keyring validation:** Windows Credential Manager and Linux Secret Service (including headless/missing-daemon error handling) remain `UNVERIFIED` on `keyring 4.2.0`.
- **Local Rust advisory tooling:** `cargo-deny` and `cargo-audit` are unavailable in this local environment; advisory checks currently rely on GitHub Actions CI (`rust-advisories` job).

## Next Actions
1. **P0 (Pre-`v0.1.0`):** Configure macOS Developer ID signing, `hardenedRuntime: true`, and Apple Notarization in a protected CI release environment (`SEC-01`), and run Linux/Windows keyring smoke tests including the no-Secret-Service Linux scenario (`SEC-07`).
2. **P1 (Short-term hardening PR `fix/security-hardening-pre-release`):** Tighten `is_allowed_navigation_url` to platform-scoped default ports (`SEC-02`), create DB/backup/snapshot files with `0o600` at creation time and reject `.tmp` symlinks via `symlink_metadata` (`SEC-03`), pin GitHub Actions to commit SHAs, expand `cargo-deny` checks, and run `npm audit` over devDependencies as well (`SEC-06`).
3. **P2 (Continuous hardening):** Strengthen backup passphrase validation/normalization (`SEC-04`), add backup rate-limiting/retention and post-migration snapshot cleanup (`SEC-05`), validate stored keyring hex format (`SEC-09`), restrict `navigate-route` to an explicit route allowlist (`SEC-10`), log `class_addMethod` failures and remove unused CSP `img-src` origins (`SEC-11`), and sync `ADR 0008`/`ADR 0009` documentation (`SEC-07`, `SEC-08`).
