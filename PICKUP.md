# Session Pickup — teteloso

## Current Status
- **Active Branch:** `refactor/persistent-app-shell-layout` (branched off `main` at `53f268d` after PR #35 merged `fix/brand-lockup-transparency-and-webp-assets`).
- **Phase:** Persistent `AppShell` and shared `AppDataProvider` lifted into `src/app/layout.tsx` (zero sidebar/brand image remounts or full-screen loading flicker across route navigation). Ready for desktop review, commit, and PR merge.

## Recently Completed
- **`refactor/persistent-app-shell-layout`:** Created `src/presentation/components/app-data-provider.tsx` (`AppDataProvider` + `useAppData()` + root theme/preference boot), moved `AppShell` into `src/app/layout.tsx` with `usePathname()` and hydration-safe clock state, removed duplicated `<AppShell>` wrappers and per-screen fetch/subscription boilerplate across `Dashboard`, `TasksPage`, and `SecondaryScreenPage`, added `.workspace-loading-state`, and verified Biome lint (`31 files`), `tsc --noEmit`, `30/30` Vitest, `next build`, and `16/16` Playwright E2E tests (including DOM-identity persistence checks for `.sidebar` and brand `<img>` elements across all six routes).
- **PR #35 (`fix/brand-lockup-transparency-and-webp-assets`):** Rebuilt `public/assets/brand/brand-lockup-teteloso.svg` cleanly via `infra/brand/build-clean-lockup.mjs` (zero backdrop blotches, hollow `e`/`o` counters), added 2× Retina WebP runtime generation to `infra/brand/sync-public-assets.mjs` (`15.7 KB` lockup, `8.1 KB` mascot), added `<link rel="preload">`, amended `ADR 0010`, and synced `AGENTS.md`, `teteloso-architect.md`, and `DEPENDENCIES.md`.
- **PR #34 (`chore/upgrade-major-dependencies`):** Upgraded all remaining major dependencies across frontend (`next 16.5.3`, `react`/`react-dom 19.3.1`, `lucide-react 1.98.0`, `typescript 7.1.2`, `@fontsource/barlow-condensed 6.0.2`, `@types/react 19.3.4`, `@types/react-dom 19.3.0`, `@types/node 26.6.12`) and Rust (`keyring 4.2.0`, `getrandom 0.4.4`, `parking_lot 0.13.0`).
- *(For earlier milestone history through PR #33, see `PLANNING/CHANGELOG.md`.)*

## Open Risks & Active Debt
- **Release readiness (Pre-`v0.1.0`):** Linux and Windows OS keyring smoke tests (on `keyring 4.2.0`), macOS Developer ID signing + Hardened Runtime + Apple Notarization, and an interactive in-app backup restore wizard remain pending before tagging `v0.1.0`.
- **Future product features:** Focus-session tracking (`Relatórios → Tempo`) and OS launch-at-login (`Iniciar com o sistema`) remain intentionally disabled until implemented.
- **Repository media footprint:** Historical Playwright visual-audit PNG traces (`evals/traces/task-5/`, `task-9/`, ~14 MB) remain committed for reference comparison; consider moving future visual captures to CI artifacts or Git LFS.

## Immediate Next Steps
1. Merge `refactor/persistent-app-shell-layout` into `main` via PR.
2. Smoke-test `cargo tauri dev` and `cargo tauri build` against an existing encrypted database to verify seamless `v5` → `v6` upgrade + encrypted pre-migration snapshot creation.
3. Run Linux/Windows OS keyring smoke tests, configure Developer ID macOS signing/notarization, and tag `v0.1.0`.
