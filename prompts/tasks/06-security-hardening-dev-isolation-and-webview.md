# Task 06: Security Hardening — Dev Isolation, WebView Defense, and Key Hygiene

## Objective

Eliminate the highest-priority local, network, and WebView security gaps identified during the architecture and security review without modifying the persisted database schema or breaking existing screens.

This task delivers Wave 1 of the security hardening plan: isolating debug builds from production user data, locking down the Next.js dev server, hardening the Tauri CSP and IPC/navigation boundary, sanitizing frontend error responses and `localStorage` preferences, tightening database file permissions, and completing encryption-key zeroization.

## Read Before Coding

Read and follow:

- `AGENTS.md`
- `prompts/system/teteloso-architect.md`
- `PICKUP.md`
- `PLANNING/PLAN.md`
- `PLANNING/BACKLOG.md`
- `PLANNING/adr/0004-debug-and-release-storage-isolation.md`
- `DEPENDENCIES.md`
- `src-tauri/tauri.conf.json`
- `src-tauri/build.rs`
- `src-tauri/Cargo.toml`
- `src-tauri/src/lib.rs`
- `src-tauri/src/infrastructure/security/database_key.rs`
- `src-tauri/src/infrastructure/persistence/encrypted_sqlite.rs`
- `src-tauri/src/infrastructure/persistence/repositories.rs`
- `src-tauri/src/interfaces/commands.rs`
- `src-tauri/src/interfaces/dto.rs`
- `src/package.json`
- `src/presentation/components/secondary-screens.tsx`
- `src/infrastructure/tauri-dashboard-gateway.ts`

Inspect the working tree before making changes and preserve any unrelated local modifications (for example, `src/package.json` changes outside this task's scope unless explicitly confirmed).

## Current State

- **S1 (Debug/release data sharing) — COMPLETED in PR #7 (`ADR 0004`):** Debug builds without `TETELOSO_TEST_PROFILE` are now isolated to `app_data_dir/dev/teteloso-dev.sqlite3` and `com.teteloso.desktop.dev` (`DevDatabaseKeyProvider`) with fail-closed canonical path and symlink checks. Preserve this isolation and its unit tests intact.
- **S2 (Dev server exposed on LAN):** `src/package.json` runs `next dev --hostname 0.0.0.0`, exposing source code, source maps, and the dev origin to every host on the local network.
- **S3 (Permissive CSP):** `src-tauri/tauri.conf.json` sets `script-src 'self' 'unsafe-inline'` and omits `base-uri`, `form-action`, `frame-ancestors`, and `object-src`.
- **S4 (Implicit IPC and open navigation):** There is no `src-tauri/capabilities/` directory, `build.rs` does not declare an explicit command allowlist, and there is no `on_navigation` guard. External GitHub links in `src/presentation/components/secondary-screens.tsx` use plain `<a target="_blank">` anchors.
- **S6 (Incomplete key zeroization):** `src-tauri/src/infrastructure/security/database_key.rs` does not zeroize the 32-byte random buffer or per-byte `format!` allocations, and early `?` returns before `key.zeroize()` in `lib.rs` skip cleanup.
- **S8 (Internal error leakage):** `src-tauri/src/interfaces/commands.rs` returns raw `error.to_string()` strings, including `rusqlite` errors with table/column names and SQL fragments.
- **S9 (Default file permissions):** `EncryptedDatabase::open` creates the database directory and SQLite file with the process default umask (typically `0755`/`0644` on Unix).
- **S10 (Unvalidated `localStorage` preferences):** `src/presentation/components/secondary-screens.tsx` casts parsed JSON directly into `LocalPreferences`, injecting arbitrary `accent` strings into `--cyan` CSS custom properties and calling `.toLowerCase()` without runtime type checks.

## Scope

### 1. Preserve debug/release isolation (S1 — Completed in PR #7)

- Already implemented in `src-tauri/src/lib.rs` and `src-tauri/src/infrastructure/security/database_key.rs` (`ADR 0004`). Keep `app_data_dir/dev/teteloso-dev.sqlite3`, `com.teteloso.desktop.dev`, `TETELOSO_TEST_PROFILE` rejection in release builds, and all symlink/collision guards intact while completing S6 (`Zeroizing`) below.

### 2. Restrict the Next.js dev server to loopback (S2)

- Update `src/package.json` so `npm run dev` defaults to `next dev --hostname 127.0.0.1`.
- Ensure `src-tauri/tauri.conf.json` (`devUrl`) and `src/playwright.config.ts` continue to work seamlessly with `127.0.0.1` / `localhost`.
- If LAN access is ever needed for mobile/device testing, provide a separate explicit opt-in script (e.g., `dev:lan`) rather than exposing the default dev server.

### 3. Harden the Tauri Content Security Policy (S3)

- Update `app.security.csp` in `src-tauri/tauri.conf.json`:
  - Remove `'unsafe-inline'` from `script-src` and rely on Tauri's build-time script hashing for exported Next.js static assets.
  - Add `base-uri 'none'; form-action 'none'; frame-ancestors 'none'; object-src 'none'`.
  - Keep `img-src` and `style-src` as tight as Next.js static export permits; document any remaining `'unsafe-inline'` on `style-src` if required by runtime CSS custom properties or Next.js hydration.
- Evaluate enabling `"freezePrototype": true` under `app.security` and verify no frontend dependency breaks.
- Verify the resulting CSP against a real production static export (`npm run build` + `cargo tauri build` or `cargo check`/bundle smoke test), not only `next dev`.

### 4. Enforce explicit Tauri capabilities, command allowlist, and navigation guard (S4)

- Add `src-tauri/capabilities/main.json` explicitly scoped to `"windows": ["main"]` with least-privilege permissions (no blanket filesystem, shell, or HTTP permissions).
- Declare the explicit list of application commands in `src-tauri/build.rs` via `tauri_build::try_build(tauri_build::Attributes::new().app_manifest(...))` so only registered IPC commands are exposed.
- Add a navigation guard (`on_navigation` on the main webview / builder) that allows only the bundled app origin (and `devUrl` in debug builds) and blocks arbitrary remote URL navigation inside the webview.
- Replace raw external `<a href="https://github.com/..." target="_blank">` navigation in `src/presentation/components/secondary-screens.tsx` with a safe external opener (`tauri-plugin-opener` with an explicit URL allowlist in desktop mode, keeping `rel="noopener noreferrer"` fallback in browser mode).

### 5. Complete encryption-key zeroization (S6)

- Refactor `src-tauri/src/infrastructure/security/database_key.rs` and `src-tauri/src/lib.rs` to hold key material in `zeroize::Zeroizing<[u8; 32]>` and `zeroize::Zeroizing<String>` so cleanup runs automatically on every exit path, including early errors.
- Encode the 32 random bytes to lowercase hex into a pre-allocated `Zeroizing<String>` (e.g., using a lookup table / `write!`) instead of per-byte `format!` allocations.
- Evaluate passing raw hex keys (`x'...'`) to SQLCipher vs. preserving backward compatibility with existing encrypted databases; **do not break existing user databases**—if changing key format would break existing databases created with passphrase PBKDF2, keep the current format and document the decision.

### 6. Sanitize IPC and startup errors (S8)

- Define a structured, serializable `CommandErrorDto` (e.g., `{ code: string, message: string }` where `message` is safe, user-facing `pt-BR`) in `src-tauri/src/interfaces/dto.rs`.
- Map domain validation errors (`DomainError`), not-found errors, and persistence/repository errors to stable error codes without exposing raw `rusqlite` SQL messages, table/column names, or host filesystem paths to the WebView.
- Keep detailed diagnostic errors strictly on the backend (structured/redacted logging that never prints key material or user secrets).
- Update `src/infrastructure/tauri-dashboard-gateway.ts` and UI error handling to consume the sanitized error messages cleanly.

### 7. Restrict database directory and file permissions on Unix (S9)

- In `src-tauri/src/infrastructure/persistence/encrypted_sqlite.rs`, on `#[cfg(unix)]`:
  - Set directory permissions on the database parent directory (when created/owned by the app) to `0o700`.
  - Set file permissions on the SQLite database file (and any sidecar `-journal`, `-wal`, `-shm` files if present) to `0o600` after opening.
- Ensure cross-platform compilation on Windows and macOS remains warning-free.

### 8. Validate device-local preferences from `localStorage` (S10)

- Extract a pure, testable parser/validator for `teteloso.preferences` (e.g., in `src/infrastructure/` or `src/domain/`) and use it in `src/presentation/components/secondary-screens.tsx`.
- Validate every field strictly at runtime:
  - `launchAtLogin`, `minimizeToTray`, `reminders`: must be `boolean`.
  - `theme`: must be one of `"Claro" | "Escuro" | "Automático"`.
  - `iconStyle`: must be one of `"Modernos" | "Clássicos"`.
  - `accent`: must be a member of the `accentColors` allowlist.
- Fall back per-field (or to `defaultPreferences`) on malformed JSON, unexpected types, or disallowed values so invalid `localStorage` state can never inject arbitrary CSS or crash rendering.

## Tests and Verification

Add targeted automated tests for every item in scope:

- **Rust unit & integration tests:**
  - Debug isolation: verify debug default path and keyring service differ from release constants and reject collision with the production database path.
  - Key zeroization & generation: verify 64-char hex output, deterministic length/charset, key reuse, missing-key failure, and existing encrypted database reopen compatibility.
  - Error sanitization: verify `rusqlite` errors and filesystem paths are mapped to safe error codes/messages without leaking SQL/table details.
  - Unix file permissions: on `#[cfg(unix)]`, open an `EncryptedDatabase` in a `tempfile::tempdir()` and assert directory mode `0o700` (when app-created) and DB file mode `0o600`.
  - Navigation allowlist helper: unit-test allowed app origins vs. blocked remote/scheme URLs (`https://evil.example`, `javascript:`, `file://`).
- **Frontend (Vitest) tests:**
  - `localStorage` preference parser: cover valid payloads, corrupted JSON, non-object payloads, non-string `iconStyle`/`theme`, CSS-injection strings in `accent` (e.g., `red; background: url(...)`), and partial valid overrides.
  - Tauri gateway error handling: verify sanitized structured errors surface clean `pt-BR` messages.
- **Config & build verification:**
  - Verify `src-tauri/capabilities/main.json` parses and matches window/plugin identifiers.
  - Verify production static build works under the hardened CSP without CSP console violations.

Run and report the exact output of:

- `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`
- `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`
- `cargo test --manifest-path src-tauri/Cargo.toml`
- `npm run typecheck` from `src/`
- `npm test` from `src/`
- `npm run build` from `src/`
- `npm run test:e2e` from `src/` (if Playwright browsers are available)

## Completion Criteria

- Debug runs without `TETELOSO_TEST_PROFILE` never read or mutate the release database or release OS keyring entry.
- `npm run dev` binds only to `127.0.0.1` by default.
- `tauri.conf.json` removes `'unsafe-inline'` from `script-src` and includes `base-uri`, `form-action`, `frame-ancestors`, and `object-src` restrictions, verified against a production frontend build.
- `src-tauri/capabilities/main.json` and `build.rs` command manifest are in place, remote navigation inside the webview is blocked, and Settings external links open safely via allowlisted opener.
- Key material is wrapped in `Zeroizing` across generation and startup without breaking existing encrypted databases.
- Tauri commands never return raw `rusqlite` SQL or filesystem details to the frontend.
- On Unix, the encrypted database file has mode `0600` and app-created database directories have mode `0700`.
- Malformed or malicious `teteloso.preferences` values in `localStorage` cannot inject CSS or crash Settings.
- All automated checks pass, or environment-specific blockers are documented honestly.

## Non-Goals, Stop Conditions & Git Authority

- **Non-Goals:** Do not add database migrations, refactor command concurrency (`Task 08`), or redesign UI layouts.
- **Stop Conditions:** Stop and report if removing `'unsafe-inline'` from `script-src` breaks Next.js static export hydration without a viable Tauri hash/nonce path, or if a key-format change would break existing encrypted databases.
- **Git Authority:** Do not commit or push unless explicitly requested.

## Completion Report

Report files changed, CSP/build verification observations, backwards-compatibility notes for existing encrypted databases, commands/tests executed and their results (marking any unrun check `UNVERIFIED`), and any residual follow-ups. Record verification results in `evals/scorecards/` using `evals/scorecards/scorecard-template.md` and update `PICKUP.md`, `PLANNING/PLAN.md`, and `PLANNING/BACKLOG.md`.
