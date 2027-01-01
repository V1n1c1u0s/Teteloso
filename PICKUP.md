# Session Pickup — teteloso

## Current Status
- **Active Branch:** `fix/security-hardening-pre-release` (branched off `main` @ `b60fa33`).
- **Phase:** Pre-release security audit (`Task 10`) completed and follow-up security hardening (`SEC-02`, `SEC-03`, `SEC-06`, `SEC-07`–`SEC-11`) implemented and verified. Ready for review, commit, and PR merge.

## Recently Completed
- **`fix/security-hardening-pre-release` (`Task 10` audit + hardening):** Added `prompts/tasks/10-security-audit-pre-release.md` and `evals/scorecards/2026-12-31-task-10-security-audit.md` (0 Critical, 0 High, 1 Medium, 5 Low, 5 Informational), tightened `is_allowed_navigation_url` to platform-scoped default ports (`SEC-02`), hardened Unix DB/snapshot/backup creation to `O_CREAT | O_EXCL` `0o600` + `0o700` app directories + symlink rejection via `symlink_metadata` (`SEC-03`), pinned all GitHub Actions in `.github/workflows/ci.yml` to commit SHAs + expanded `cargo-deny` (`advisories bans sources` in `src-tauri/deny.toml`) + audited devDependencies in `npm audit` (`SEC-06`), synced `ADR 0008` and `ADR 0009` (`SEC-07`, `SEC-08`), validated 64-char lowercase hex keyring keys (`SEC-09`), restricted `navigate-route` to an exact route allowlist (`SEC-10`), logged `class_addMethod` failures and removed unused `asset:`/`http://asset.localhost` CSP `img-src` origins (`SEC-11`).
- **PR #36 (`refactor/persistent-app-shell-layout`):** Created `src/presentation/components/app-data-provider.tsx` (`AppDataProvider` + `useAppData()` + root theme/preference boot), moved `AppShell` into `src/app/layout.tsx` with `usePathname()` and hydration-safe clock state, removed duplicated `<AppShell>` wrappers and per-screen fetch/subscription boilerplate across `Dashboard`, `TasksPage`, and `SecondaryScreenPage`, added `.workspace-loading-state`, and verified Biome lint, `tsc --noEmit`, Vitest, `next build`, and Playwright E2E tests.
- **PR #35 (`fix/brand-lockup-transparency-and-webp-assets`):** Rebuilt `public/assets/brand/brand-lockup-teteloso.svg` cleanly via `infra/brand/build-clean-lockup.mjs` (zero backdrop blotches, hollow `e`/`o` counters), added 2× Retina WebP runtime generation to `infra/brand/sync-public-assets.mjs` (`15.7 KB` lockup, `8.1 KB` mascot), added `<link rel="preload">`, amended `ADR 0010`, and synced `AGENTS.md`, `teteloso-architect.md`, and `DEPENDENCIES.md`.
- **PR #34 (`chore/upgrade-major-dependencies`):** Upgraded all remaining major dependencies across frontend (`next 16.5.3`, `react`/`react-dom 19.3.1`, `lucide-react 1.98.0`, `typescript 7.1.2`, `@fontsource/barlow-condensed 6.0.2`, `@types/react 19.3.4`, `@types/react-dom 19.3.0`, `@types/node 26.6.12`) and Rust (`keyring 4.2.0`, `getrandom 0.4.4`, `parking_lot 0.13.0`).
- *(For earlier milestone history through PR #33, see `PLANNING/CHANGELOG.md`.)*

## Open Risks & Active Debt
- **Release readiness (Pre-`v0.1.0`):** macOS Developer ID signing + Hardened Runtime + Apple Notarization (`SEC-01`), Linux and Windows OS keyring smoke tests on `keyring 4.2.0` (including Linux environments without Secret Service, `SEC-07`), and an interactive in-app backup restore wizard remain pending before tagging `v0.1.0`.
- **Deferred security hardening (P2 UX decisions):** Backup passphrase entropy/normalization policy (`SEC-04`) and backup rate-limiting / retention pruning + post-migration snapshot cleanup (`SEC-05`).
- **Future product features:** Focus-session tracking (`Relatórios → Tempo`) and OS launch-at-login (`Iniciar com o sistema`) remain intentionally disabled until implemented.
- **Repository media footprint:** Historical Playwright visual-audit PNG traces (`evals/traces/task-5/`, `task-9/`, ~14 MB) remain committed for reference comparison; consider moving future visual captures to CI artifacts or Git LFS.

## Immediate Next Steps
1. Review, commit, and merge `fix/security-hardening-pre-release` into `main` via PR (verifying GitHub Actions CI + expanded `cargo-deny check advisories bans sources`).
2. Smoke-test `cargo tauri dev` and `cargo tauri build` against an existing encrypted database to verify seamless `v5` → `v6` upgrade + encrypted pre-migration snapshot creation.
3. Run Linux/Windows OS keyring smoke tests, configure Developer ID macOS signing/notarization (`SEC-01`), and tag `v0.1.0`.
