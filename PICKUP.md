# Session Pickup — teteloso

## Current Status
- **Active Branch:** `fix/brand-lockup-transparency-and-webp-assets` (branched off `main` at `a4777e8` after PR #34 merged `chore/upgrade-major-dependencies`).
- **Phase:** Brand lockup transparency fix and 2× Retina WebP runtime image optimization complete (`2.35 MB` SVG+base64 → `23.8 KB` native WebP + `<link rel="preload">`). Ready for user review, commit, and PR merge.

## Recently Completed
- **`fix/brand-lockup-transparency-and-webp-assets`:** Rebuilt `public/assets/brand/brand-lockup-teteloso.svg` cleanly via `infra/brand/build-clean-lockup.mjs` (zero backdrop blotches, hollow `e`/`o` counters, crisp wordmark edges), extended `infra/brand/sync-public-assets.mjs` to generate 2× Retina WebP runtime assets (`brand-lockup-teteloso.webp` `15.7 KB`, `brand-mascot-genie.webp` `8.1 KB`), added `<link rel="preload">` and explicit `width`/`height`/`decoding="sync"` to brand images, and verified Biome lint, `tsc --noEmit`, `30/30` Vitest, `next build`, `4/4` brand SVG evals, and `15/15` Playwright E2E tests.
- **PR #34 (`chore/upgrade-major-dependencies`):** Upgraded all remaining major dependencies across frontend (`next 16.5.3`, `react`/`react-dom 19.3.1`, `lucide-react 1.98.0`, `typescript 7.1.2`, `@fontsource/barlow-condensed 6.0.2`, `@types/react 19.3.4`, `@types/react-dom 19.3.0`, `@types/node 26.6.12`) and Rust (`keyring 4.2.0`, `getrandom 0.4.4`, `parking_lot 0.13.0`); verified on `cargo tauri dev`.
- **PR #33 (`chore/update-minor-dependencies`):** Updated all compatible minor/patch dependencies in `src/package-lock.json` and `src-tauri/Cargo.lock` on `rustc 1.101.0`.
- *(For earlier milestone history through PR #32, see `PLANNING/CHANGELOG.md`.)*

## Open Risks & Active Debt
- **Release readiness (Pre-`v0.1.0`):** Linux and Windows OS keyring smoke tests (on `keyring 4.2.0`), macOS Developer ID signing + Hardened Runtime + Apple Notarization, and an interactive in-app backup restore wizard remain pending before tagging `v0.1.0`.
- **Future product features:** Focus-session tracking (`Relatórios → Tempo`) and OS launch-at-login (`Iniciar com o sistema`) remain intentionally disabled until implemented.
- **Repository media footprint:** Historical Playwright visual-audit PNG traces (`evals/traces/task-5/`, `task-9/`, ~14 MB) remain committed for reference comparison; consider moving future visual captures to CI artifacts or Git LFS.

## Immediate Next Steps
1. Merge `fix/brand-lockup-transparency-and-webp-assets` into `main` via PR, then start `refactor/persistent-app-shell-layout` to persist `AppShell` in `src/app/layout.tsx`.
2. Smoke-test `cargo tauri dev` and `cargo tauri build` against an existing encrypted database to verify seamless `v5` → `v6` upgrade + encrypted pre-migration snapshot creation.
3. Run Linux/Windows OS keyring smoke tests, configure Developer ID macOS signing/notarization, and tag `v0.1.0`.
