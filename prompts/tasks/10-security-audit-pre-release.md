# Task 10: Pre-Release Security Audit (Read-Only)

## Execution Mode
- **Mode:** `Read-Only Audit` — do not edit, create, or delete application source code, configuration, migrations, scripts, or CI files. Only the repeatable task brief and audit scorecard may be written when explicitly approved.
- **Branch Base:** Current `main` (inspect in place without modifying tracked source files).

## Objective
Perform a full-coverage, evidence-based security audit of **teteloso** (Tauri v2, Rust, Next.js static export, TypeScript, SQLCipher, OS keyring, and native macOS FFI) ahead of tagging `v0.1.0`. Verify every attack surface against the local-first desktop threat model (`ADR 0009`), detect any security drift from accepted ADRs (`0004`, `0008`, `0009`, `0010`) following recent dependency upgrades and layout refactors, and produce a prioritized remediation plan (`P0` / `P1` / `P2`).

## Read Before Auditing
- `AGENTS.md`
- `prompts/system/teteloso-architect.md`
- `PICKUP.md`
- `DEPENDENCIES.md`
- `macos-signing-and-notarization-notes.md`
- `PLANNING/adr/0004-debug-and-release-storage-isolation.md`
- `PLANNING/adr/0008-webview-security-ipc-capabilities-and-key-hygiene.md`
- `PLANNING/adr/0009-security-threat-model-and-key-recovery.md`
- `PLANNING/adr/0010-async-db-utc-jiff-and-single-source-assets.md`
- `src-tauri/tauri.conf.json`, `src-tauri/capabilities/main.json`, `src-tauri/build.rs`, `src-tauri/Cargo.toml`, `src-tauri/deny.toml`
- `src-tauri/src/` (all modules: `lib.rs`, `interfaces/`, `application/`, `domain/`, `infrastructure/`)
- `src/` (`package.json`, `next.config.mjs`, `app/`, `domain/`, `application/`, `infrastructure/`, `presentation/`)
- `infra/brand/*`, `src/scripts/*`, `src-tauri/scripts/*`
- `.github/workflows/ci.yml`, `.github/dependabot.yml`

## Current State
- `main` (`b60fa33`) includes completed security hardening (`Task 06`), data safety and encrypted backups (`Task 07`), async DB commands and UTC `jiff` standardization (`Task 08`), UI fidelity polish (`Task 09`), major dependency upgrades (`next 16.5.3`, `react 19.3.1`, `keyring 4.2.0`, `getrandom 0.4.4`, `parking_lot 0.13.0`), and the persistent `AppShell` / `AppDataProvider` layout refactor.
- Pre-`v0.1.0` signing/notarization (`Developer ID Application`, `Hardened Runtime`, Apple Notarization) and cross-platform Linux/Windows OS keyring smoke tests remain documented open blockers (`ADR 0009`, `PICKUP.md`).

## Scope
Audit all seven attack surfaces using only verified code, configuration, and real command outputs:

1. **WebView ↔ Rust Boundary (Tauri v2 IPC, Capabilities & CSP):**
   - Audit `src-tauri/tauri.conf.json`, `src-tauri/capabilities/main.json`, `src-tauri/build.rs`, `src-tauri/src/lib.rs`, and `src-tauri/src/interfaces/{commands,dto,state}.rs`.
   - Verify least-privilege capabilities, synchronization across `generate_handler!`, `APP_COMMANDS`, and `capabilities/main.json`, default new-window handling, local-origin IPC enforcement, CSP directives, release-only `Object.freeze(Object.prototype)`, `on_navigation`, `open_external_url` allowlist, backend input bounds, and sanitized `CommandErrorDto` responses.
2. **Cryptography, Key Management, SQLCipher & Encrypted Backups:**
   - Audit `src-tauri/src/infrastructure/security/database_key.rs`, `src-tauri/src/infrastructure/persistence/encrypted_sqlite.rs`, and `SqliteBackupRepository` in `repositories.rs`.
   - Verify `Zeroizing` key/passphrase hygiene (no leaks in logs, `Debug`, panics, or unzeroized clones), SQLCipher key format and `ATTACH ... KEY` parameterization, debug/release/test storage and keyring isolation (`ADR 0004`), Unix `0700`/`0600` permissions (including umask, TOCTOU, and symlink handling), passphrase policy, and backup/snapshot retention.
3. **SQLite Persistence, Migrations & Concurrency:**
   - Audit all SQL queries (`repositories.rs`, `encrypted_sqlite.rs`, `migrations/v1..v5*.sql`) for strict parameterization vs. `format!`, fail-closed downgrade protection (`UnsupportedSchemaVersion`), migration atomicity (`v1`–`v6`), `CHECK` constraints, `PRAGMA foreign_keys`/`foreign_key_check`/`quick_check` caching, and `spawn_blocking` + `parking_lot::Mutex` locking.
4. **Rust `unsafe`, Native macOS FFI & Packaging:**
   - Audit every `unsafe` block and Objective-C/Cocoa integration (`native_notifier.rs`, `lib.rs` terminate guard and Dock icon) for pointer validity, ABI correctness, main-thread invariants, lifetimes, and notification payload handling.
   - Review macOS bundle settings (`signingIdentity`, `hardenedRuntime`, entitlements, notarization posture).
5. **Frontend Next.js / TypeScript & Dev Server:**
   - Audit `src/` for DOM/XSS sinks (`dangerouslySetInnerHTML`, `innerHTML`, `eval`, dynamic `href`/`src`, `target="_blank"`), runtime `localStorage` validation (`parseLocalPreferences`), `navigate-route` event handling, dev server loopback binding (`127.0.0.1`), and browser demo-mode separation.
6. **Supply Chain, `infra/` Scripts & CI/CD:**
   - Audit `.github/workflows/ci.yml`, `.github/dependabot.yml`, `src-tauri/deny.toml`, `infra/brand/*`, `src/scripts/*`, and `src-tauri/scripts/*` for `GITHUB_TOKEN` least privilege, action pinning by SHA, expression injection, `cargo-deny`/`npm audit` coverage, and safe subprocess invocation.
   - Run available automated security checks and record exact outputs; mark unavailable tools or unrun checks `UNVERIFIED` with the concrete reason.
7. **ADR Security Drift Detection:**
   - Cross-check every security control promised in ADRs `0004`, `0008`, `0009`, and `0010` against the current code and resolved crate versions (`Cargo.lock`).

## Non-Goals
- Do not modify any source code, migrations, manifests, scripts, or CI workflows (`src/`, `src-tauri/`, `infra/`, `.github/`).
- Do not weaken SQLCipher encryption, bypass OS keyring protection, or touch production user databases.
- Do not report speculative vulnerabilities without exact `path:line` evidence and a realistic attack path within the `ADR 0009` threat model.

## Stop Conditions & Rollback
- Stop immediately if any verification command risks mutating user data or writing outside ignored build/temp directories.
- Preserve unrelated working-tree changes; never run destructive git commands (`git reset --hard`, `git checkout --`).

## Git & Authority Boundaries
- Do not commit, amend, tag, or push unless explicitly requested.
- Keep application source paths clean (`git status` must show zero modifications under `src/`, `src-tauri/`, `infra/`, `.github/`).

## Tests & Verification Gate
Execute read-only static, unit, and dependency checks and record exact outputs (mark any unexecuted check `UNVERIFIED` with its blocker):

```bash
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml
npm --prefix src run lint
npm --prefix src run typecheck
npm --prefix src test
npm --prefix src audit --omit=dev --audit-level=moderate
npm --prefix src audit --audit-level=low
```

If `cargo-deny` or `cargo-audit` are installed locally, also run:

```bash
cargo deny --manifest-path src-tauri/Cargo.toml --config src-tauri/deny.toml check
cargo audit --file src-tauri/Cargo.lock
```

## Completion Report
Deliver:
1. **Executive Summary** with severity counts (`CRITICAL`, `HIGH`, `MEDIUM`, `LOW`, `INFORMATIONAL`) and `v0.1.0` release blockers.
2. **Detailed Findings (`[SEC-XX]`)** sorted by severity, each with CWE/OWASP class, exact `path:line` evidence, exploit scenario, ADR drift status, concrete remediation, and suggested regression test.
3. **Verified Controls Matrix** (`PASS`, `FAIL`, `PARTIAL`, `UNVERIFIED`) mapped against ADRs `0004`, `0008`, `0009`, and `0010`.
4. **Prioritized Remediation Plan** (`P0` pre-`v0.1.0`, `P1` short-term, `P2` continuous hardening).
5. **Official Scorecard** saved under `evals/scorecards/YYYY-MM-DD-task-10-security-audit.md` using `evals/scorecards/scorecard-template.md`.
