# Session Pickup — teteloso

## Current Status
- **Active Branch:** `chore/ai-workflow-hygiene-and-ci` (branched off `main` at `1ff20e9` after PR #11 merged ADRs `0004`–`0007` and planning sync).
- **Phase:** Wave 1 remediation from the read-only AI-assisted development practices audit: syncing router/handoff/dependency docs, rebasing queued task prompts (`Tasks 06`–`08`), standardizing delegation & scorecard templates, fixing pre-existing `clippy` lints, and landing GitHub Actions CI + Dependabot + toolchain pins.

## Recently Completed
- Conducted a read-only audit of AI-assisted development practices across Progressive Disclosure, Scoped Agent Delegation, Structured Reports, and CI/Governance.
- Synced `AGENTS.md`, `prompts/system/teteloso-architect.md`, `DEPENDENCIES.md`, `.gitignore`, and ADRs `0001`–`0003`/`0005`; archived older milestone history into `PLANNING/CHANGELOG.md`.
- Rebased `prompts/tasks/06`–`08` against `main` (`S1` done, `Task 07` → `v5`/`ADR 0008`, `Task 08` → `v6`/17 commands) and added `prompts/tasks/task-brief-template.md` and `evals/scorecards/scorecard-template.md`.
- Added `.github/workflows/ci.yml`, `.github/dependabot.yml`, `rust-toolchain.toml`, `src-tauri/deny.toml`, and `src/package.json` `engines.node`; fixed 4 pre-existing `cargo clippy` errors and documented missing `// SAFETY:` comments.
- *(For full historical milestone records through PR #11, see `PLANNING/CHANGELOG.md`.)*

## Open Risks & Active Debt
- **Task 06 remaining (High):** `next dev` binds `0.0.0.0`; `tauri.conf.json` allows `script-src 'unsafe-inline'`; no `src-tauri/capabilities/` or `build.rs` command allowlist; no `on_navigation` guard; raw `rusqlite` errors cross IPC; `database_key.rs` lacks `Zeroizing`; unvalidated `localStorage` preferences.
- **Task 07 (High):** `EncryptedDatabase::migrate` does not fail closed on `user_version > LATEST_SCHEMA_VERSION`; no encrypted backup/recovery flow yet; Settings → `Backup` copy needs alignment until implemented.
- **Task 08 (Medium):** 15 of 17 Tauri commands remain synchronous; `src-tauri/src/domain/` still derives `serde`; `AppState.connection` is `pub`; brand SVGs are committed in 3 directories; raw trace PNGs (~14 MB) live in Git.
- **Frontend linting (Medium):** `src/package.json` has `tsc --noEmit` but no ESLint/Biome linter yet (tracked for follow-up to avoid unrequested dependency churn in this wave).

## Immediate Next Steps
1. Review and merge `chore/ai-workflow-hygiene-and-ci` into `main` via PR.
2. Execute remaining items of `Task 06` (`prompts/tasks/06-security-hardening-dev-isolation-and-webview.md`) on a dedicated branch off `main`.
3. Execute `Task 07` (`prompts/tasks/07-data-safety-migrations-backups-and-ci.md`: schema downgrade guard, migration `v5` `CHECK` constraints, encrypted backup/recovery, `ADR 0008` threat model).
4. Execute `Task 08` (`prompts/tasks/08-architecture-concurrency-contracts-and-cleanup.md`: async DB execution, cached `quick_check`, Clean Architecture boundaries, split endpoints, UTC timestamps `v6`, single-source SVG assets).
5. Run Linux/Windows OS keyring smoke tests, configure Developer ID macOS signing/notarization, and tag `v0.1.0`.
