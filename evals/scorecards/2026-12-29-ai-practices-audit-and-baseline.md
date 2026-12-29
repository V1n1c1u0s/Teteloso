# Scorecard: AI Practices Audit & Wave 1 Workflow Hygiene / CI Baseline

## Metadata
- **Date:** 2026-12-29
- **Branch / Commit:** `chore/ai-workflow-hygiene-and-ci` (branched off `main` @ `1ff20e9`)
- **Scope / PR:** AI-assisted development practices audit + Wave 1 remediations (Items 1–3: router/handoff/deps/ADR sync, Tasks `06`–`08` rebase, delegation & scorecard templates, GitHub Actions CI + Dependabot + toolchain pins, `clippy` fixes, and `// SAFETY:` documentation)
- **Execution Mode:** Scoped Write Pass (following a strictly read-only audit)

## Observed Facts & Verification Commands

| Check | Command | Result |
| --- | --- | --- |
| Rust format | `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | Pass |
| Rust clippy | `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | Pass (0 issues after fixing 4 pre-existing lint errors in `task.rs` and `lib.rs`) |
| Rust tests | `cargo test --manifest-path src-tauri/Cargo.toml` | Pass (40 passed, 1 ignored manual test-profile verifier) |
| Rust advisories | `cargo deny check advisories` | `UNVERIFIED` (`cargo-deny` not installed locally; enforced in CI via `.github/workflows/ci.yml` + `src-tauri/deny.toml`) |
| TS typecheck | `npm --prefix src run typecheck` | Pass |
| TS unit tests | `npm --prefix src test` | Pass (2 files, 18 tests passed) |
| Frontend build | `npm --prefix src run build` | Pass (9/9 static routes exported) |
| Frontend audit | `npm --prefix src audit --omit=dev --audit-level=moderate` | Pass (0 vulnerabilities) |
| Playwright E2E | `npm --prefix src run test:e2e` | `UNVERIFIED` (not run; no UI runtime behavior modified in this wave) |
| Brand SVG eval | `python3 -m unittest discover -s evals/tests -p 'test_brand_svg.py' -v` | Pass (3 passed across all 9 files) |
| Config syntax | `ruby -ryaml` + Python `json`/`tomllib` checks on `.github/workflows/ci.yml`, `.github/dependabot.yml`, `rust-toolchain.toml`, `src-tauri/deny.toml`, `src/package.json` | Pass (`YAML OK`, `JSON/TOML OK`) |

- **Evidence paths:** `.github/workflows/ci.yml`, `.github/dependabot.yml`, `rust-toolchain.toml`, `src-tauri/deny.toml`, `AGENTS.md`, `prompts/system/teteloso-architect.md`, `PICKUP.md`, `PLANNING/CHANGELOG.md`, `DEPENDENCIES.md`, `prompts/tasks/task-brief-template.md`, `evals/scorecards/scorecard-template.md`, `prompts/tasks/06–08`, `PLANNING/adr/0001–0003,0005`, `src-tauri/src/domain/task.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/infrastructure/notifications/native_notifier.rs`.

## Inferred Causes & Decisions
- **Root cause of drift:** Rapid feature/fix delivery across PRs `#4`–`#10` advanced schema version to `v4`, expanded Tauri commands to 17, and added ADRs `0004`–`0007` without an enforced CI gate or a rebase pass on queued prompts `06`–`08`.
- **Clippy baseline discovery:** Running `cargo clippy --all-targets -- -D warnings` under Rust 1.95 surfaced 4 pre-existing lint errors (`derivable_impls` on `TaskPriority`, 2 `collapsible_match` arms in `lib.rs`, and `manual_c_str_literals` in `install_macos_terminate_guard`), confirming why CI enforcement was needed before further code refactors.
- **Branch scoping decision:** Kept Wave 1 focused on workflow hygiene, documentation/prompt alignment, templates, CI/Dependabot/toolchain pins, and zero-behavior-change Rust lint/`// SAFETY:` fixes so Tasks `06`, `07`, and `08` each land on dedicated, reviewable GitHub Flow branches.

## Open Risks & Active Debt
- **Task 06 remaining (High):** Dev server binds `0.0.0.0`, CSP still permits `script-src 'unsafe-inline'`, no `src-tauri/capabilities/` or `build.rs` command allowlist, no `on_navigation` guard, raw `rusqlite` errors cross IPC, incomplete `Zeroizing` in `database_key.rs`, and unvalidated `localStorage` preferences.
- **Task 07 remaining (High):** `EncryptedDatabase::migrate` does not reject `user_version > LATEST_SCHEMA_VERSION`; no encrypted backup/recovery implementation yet (Settings → `Backup` copy still needs alignment until shipped); `ADR 0008` threat model not yet authored.
- **Task 08 remaining (Medium):** 15 synchronous Tauri commands remain on the main thread; `src-tauri/src/domain/` still derives `serde`; `AppState.connection` is `pub`; brand SVGs are committed in 3 directories; ~14 MB of raw PNG captures remain tracked under `evals/traces/`.
- **Tooling gaps (Medium):** Frontend ESLint/Biome linting is not yet installed; `cargo-deny` and Linux CI execution have not yet run on GitHub Actions (`UNVERIFIED` until PR opens).
- **Historical verification note (PRs `#4`–`#10`):** Feature/security behavior from PRs `#4`–`#10` (debug isolation, `v4` reminders, `UNUserNotificationCenter`, `Cmd+Q` Dock hiding, `DateTimeFields`, `ConfirmDialog`) is covered by existing Rust (`40` tests) and Vitest (`18` tests) suites, while macOS bundled `.app` notification/Dock lifecycle and Linux/Windows keyring checks remain manual/platform-dependent (`UNVERIFIED` on headless runners).

## Next Actions
1. Review and commit/merge `chore/ai-workflow-hygiene-and-ci` via PR to activate GitHub Actions CI on `main`.
2. Branch off `main` for remaining `Task 06` security hardening (`fix/security-hardening-webview-and-ipc`).
3. Branch off `main` for `Task 07` data safety (`v5` constraints, schema downgrade guard, encrypted backup/recovery, `ADR 0008`, frontend linting).
4. Branch off `main` for `Task 08` architecture cleanup (async DB, domain purity, `v6` UTC timestamps, single-source SVGs, trace binary hygiene).
