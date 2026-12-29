# Scorecard: Task 06 — Security Hardening (WebView Defense, Capabilities, IPC & Key Hygiene)

## Metadata
- **Date:** 2026-12-29
- **Branch / Commit:** `fix/security-hardening-webview-and-ipc` (branched off `main` @ `5b9f877`)
- **Scope / PR:** Task 06 remaining items (`S2`, `S3`, `S4`, `S6`, `S8`, `S9`, `S10`); `S1` preserved from PR #7 (`ADR 0004`)
- **Execution Mode:** Scoped Write Pass

## Observed Facts & Verification Commands

| Check | Command | Result |
| --- | --- | --- |
| Rust format | `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | Pass |
| Rust clippy | `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | Pass (0 issues) |
| Rust tests | `cargo test --manifest-path src-tauri/Cargo.toml` | Pass (48 passed, 1 ignored — includes 8 new security tests) |
| Rust release check | `cargo check --manifest-path src-tauri/Cargo.toml --release` | Pass (37.48s; compiles `capabilities/main.json`, `build.rs` command manifest, release isolation gates, and build-time CSP hashing over `src/out/`) |
| Capability manifest | `python3 -c 'import json; cap=json.load(open("src-tauri/capabilities/main.json")); ...'` | Pass (`windows: ["main"]`, 20 explicit permissions) |
| TS typecheck | `npm --prefix src run typecheck` | Pass |
| TS unit tests | `npm --prefix src test` | Pass (4 files, 26 tests passed — includes 5 `localStorage` validation tests and 3 sanitized error tests) |
| Frontend build | `npm --prefix src run build` | Pass (9/9 static routes exported; `src/out/index.html` contains 6 inline RSC `<script>` tags + 8 external `<script>` tags) |
| Playwright E2E | `npm --prefix src run test:e2e` | Pass (14 passed in 16.5s against `127.0.0.1:3000` dev server) |
| Brand SVG eval | `python3 -m unittest discover -s evals/tests -p 'test_brand_svg.py' -v` | Pass (3 passed) |
| Production static export under `Object.freeze(Object.prototype)` | Playwright headless Chromium serving `src/out/` across all 6 routes with `Object.freeze(Object.prototype)` init script | Pass (all 6 routes hydrated, 0 `pageerror`s) |
| Bundled `.app` & dev interactive WebView smoke test | User ran `cargo tauri build` and `cargo tauri dev` after moving `Object.freeze(Object.prototype)` to release-only | Pass (both `cargo tauri build` and `cargo tauri dev` launched and initialized the dashboard cleanly) |

- **Evidence paths:**
  - `src/package.json`, `src/playwright.config.ts` (`S2`)
  - `src-tauri/tauri.conf.json` (`S3`)
  - `src-tauri/capabilities/main.json`, `src-tauri/build.rs`, `src-tauri/Cargo.toml`, `src-tauri/src/lib.rs`, `src-tauri/src/interfaces/commands.rs`, `src/presentation/components/secondary-screens.tsx` (`S4`)
  - `src-tauri/src/infrastructure/security/database_key.rs`, `src-tauri/src/lib.rs` (`S6`)
  - `src-tauri/src/application/ports.rs`, `src-tauri/src/application/use_cases.rs`, `src-tauri/src/infrastructure/notifications/native_notifier.rs`, `src-tauri/src/interfaces/dto.rs`, `src-tauri/src/interfaces/commands.rs`, `src/infrastructure/tauri-dashboard-gateway.ts`, `src/infrastructure/tauri-dashboard-gateway.test.ts` (`S8`)
  - `src-tauri/src/infrastructure/persistence/encrypted_sqlite.rs` (`S9`)
  - `src/domain/local-preferences.ts`, `src/domain/local-preferences.test.ts`, `src/presentation/components/secondary-screens.tsx` (`S10`)

## Inferred Causes & Decisions
- **CSP & `freezePrototype` trade-off:** Removed `'unsafe-inline'` from `script-src` (relying on Tauri v2's build-time `'sha256-...'` hashing for Next.js static export's 6 inline RSC scripts) and added `base-uri 'none'; form-action 'none'; frame-ancestors 'none'; object-src 'none'`. Retained `style-src 'self' 'unsafe-inline'` because Settings and dynamic UI swatches write runtime inline CSS custom properties (`--cyan`, `--swatch`). Enabling global `freezePrototype: true` broke `cargo tauri dev` because Next.js 15's dev-only `next-devtools` bundle assigns `.toString` on plain objects (`TypeError: Cannot assign to read only property 'toString'`), stalling hydration at `"Carregando painel…"`. Keeping `freezePrototype: false` in `tauri.conf.json` and injecting `Object.freeze(Object.prototype);` via `.js_init_script(...)` strictly under `#[cfg(not(debug_assertions))]` preserves full prototype-pollution hardening in release builds (verified across all 6 exported routes with 0 errors) while keeping `cargo tauri dev` functional.
- **Least-privilege capabilities & external links:** Scoped `src-tauri/capabilities/main.json` to `["main"]` with only `core:event:allow-listen`, `core:event:allow-unlisten`, and the 18 explicit `allow-*` app commands declared in `src-tauri/build.rs`. Rather than exposing `opener:allow-open-url` to the WebView, `open_external_url` enforces a compile-time exact-URL allowlist in Rust before calling `tauri_plugin_opener::OpenerExt`.
- **SQLCipher key format backward compatibility (`S6`):** Wrapped 32-byte RNG output and 64-character lowercase hex encoding in `zeroize::Zeroizing` (eliminating per-byte `format!` allocations and manual `zeroize()` drop gaps) while keeping the existing passphrase format for `PRAGMA key` so previously created encrypted user databases open without migration or re-encryption.
- **Structured IPC errors (`S8`):** Added `ApplicationError::Validation(DomainError)`, `NotificationPermissionDenied`, and `NotificationDelivery(String)` so `CommandErrorDto` maps domain validation and OS permission denials to stable codes and `pt-BR` copy while logging raw `rusqlite`/backend errors only to stderr.

## Open Risks & Active Debt
- **Remaining roadmap waves:** `Task 07` (fail-closed schema downgrade guard, `v5` `CHECK` constraints, encrypted backup/recovery, `ADR 0009`, frontend linting) and `Task 08` (async DB commands, domain `serde` removal, UTC timestamps `v6`, single-source SVGs) remain open.
- **Frontend dependency upgrades:** Because `Object.freeze(Object.prototype)` runs only in release builds (`ADR 0008`), future Next.js/frontend dependency upgrades should continue verifying `src/out/` under a frozen `Object.prototype`.

## Next Actions
1. Review and merge `fix/security-hardening-webview-and-ipc` into `main` via PR (validating GitHub Actions CI + `cargo-deny`).
2. Start `Task 07` on a fresh branch off `main`.
