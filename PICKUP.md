# Session Pickup — teteloso

## Current Status
- **Active Branch:** `fix/security-hardening-webview-and-ipc` (branched off `main` at `5b9f877` after PR #12 merged AI workflow hygiene, templates, and GitHub Actions CI).
- **Phase:** Completed remaining Wave 1 security hardening (`Task 06`: `S2`–`S4`, `S6`, `S8`–`S10`) and documented decisions in `ADR 0008`. Ready for PR merge; next engineering focus is `Task 07` (schema downgrade guard, `v5` `CHECK` constraints, encrypted backups, `ADR 0009`, and frontend linting).

## Recently Completed
- **Task 06 remaining (`fix/security-hardening-webview-and-ipc`):** Bound `next dev` to `127.0.0.1` (`dev:lan` opt-in), tightened CSP (`script-src 'self'`, `base-uri`/`form-action`/`frame-ancestors`/`object-src 'none'`, release-only `Object.freeze(Object.prototype)` so Next.js 15 `next-devtools` stays compatible in `cargo tauri dev`), added `src-tauri/capabilities/main.json` + `build.rs` 18-command allowlist + `on_navigation` guard + allowlisted `open_external_url` (`tauri-plugin-opener`), wrapped key material in `Zeroizing`, sanitized all IPC errors via `CommandErrorDto`, enforced Unix `0700`/`0600` DB permissions, validated `localStorage` preferences (`src/domain/local-preferences.ts`), authored `PLANNING/adr/0008-webview-security-ipc-capabilities-and-key-hygiene.md`, verified both `cargo tauri build` and `cargo tauri dev`, and recorded `evals/scorecards/2026-12-29-task-6-security-hardening.md`.
- **PR #12 (`chore/ai-workflow-hygiene-and-ci`):** Synced `AGENTS.md`, `teteloso-architect.md`, `PICKUP.md` (+ `PLANNING/CHANGELOG.md`), `DEPENDENCIES.md`, `.gitignore`, ADRs `0001`–`0003`/`0005`; rebased Tasks `06`–`08`; added `task-brief-template.md` and `scorecard-template.md`; landed `.github/workflows/ci.yml`, `.github/dependabot.yml`, `rust-toolchain.toml`, `src-tauri/deny.toml`, and `engines.node`; fixed pre-existing `clippy` lints.
- *(For historical milestone records through PR #11, see `PLANNING/CHANGELOG.md`.)*

## Open Risks & Active Debt
- **Task 07 (High):** `EncryptedDatabase::migrate` does not fail closed on `user_version > LATEST_SCHEMA_VERSION`; no encrypted backup/recovery flow yet (Settings → `Backup` copy still needs alignment until implemented); `ADR 0009` threat model not yet authored.
- **Task 08 (Medium):** 16 of 18 Tauri commands remain synchronous; `src-tauri/src/domain/` still derives `serde`; `AppState.connection` is `pub`; brand SVGs are committed in 3 directories; raw trace PNGs (~14 MB) live in Git.
- **Frontend linting (Medium):** `src/package.json` has `tsc --noEmit` but no ESLint/Biome linter yet (tracked in `Task 07`).

## Immediate Next Steps
1. Review and merge `fix/security-hardening-webview-and-ipc` into `main` via PR.
2. Execute `Task 07` (`prompts/tasks/07-data-safety-migrations-backups-and-ci.md`: schema downgrade guard, migration `v5` `CHECK` constraints, encrypted backup/recovery, `ADR 0009` threat model, and frontend linting).
3. Execute `Task 08` (`prompts/tasks/08-architecture-concurrency-contracts-and-cleanup.md`: async DB execution, cached `quick_check`, Clean Architecture boundaries, split endpoints, UTC timestamps `v6`, single-source SVG assets).
4. Run Linux/Windows OS keyring smoke tests, configure Developer ID macOS signing/notarization, and tag `v0.1.0`.
