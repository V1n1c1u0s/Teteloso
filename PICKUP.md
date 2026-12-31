# Session Pickup — teteloso

## Current Status
- **Active Branch:** `chore/upgrade-major-dependencies` (branched off `main` at `794757d` after PR #33 merged `chore/update-minor-dependencies`).
- **Phase:** Full dependency major upgrade complete (`chore/upgrade-major-dependencies`: Next.js `16.5.3`, React `19.3.1`, TypeScript `7.1.2`, `lucide-react 1.98.0`, `@fontsource/barlow-condensed 6.0.2`, `keyring 4.2.0`, `getrandom 0.4.4`, `parking_lot 0.13.0`). Ready for PR review/merge; next milestone is pre-`v0.1.0` platform checks and release packaging.

## Recently Completed
- **`chore/upgrade-major-dependencies`:** Upgraded all remaining major dependencies across frontend (`next 16.5.3`, `react`/`react-dom 19.3.1`, `lucide-react 1.98.0`, `typescript 7.1.2`, `@fontsource/barlow-condensed 6.0.2`, `@types/react 19.3.4`, `@types/react-dom 19.3.0`, `@types/node 26.6.12`, plus `tsconfig.json` `react-jsx` and `<html data-scroll-behavior="smooth">`) and Rust (`keyring 4.2.0`, `getrandom 0.4.4`, `parking_lot 0.13.0`); synced `DEPENDENCIES.md` and verified Biome lint, `tsc --noEmit`, `30/30` Vitest, `next build`, `15/15` Playwright E2E, `npm audit` (0 vulnerabilities), `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (`56 passed, 1 ignored`), and brand SVG evals (`4/4`).
- **PR #33 (`chore/update-minor-dependencies`):** Updated all compatible minor/patch dependencies in `src/package-lock.json` and `src-tauri/Cargo.lock` on `rustc 1.101.0`.
- **PR #32 (`fix/bounded-scrollable-panels`):** Bounded dynamic list containers across all six screens with internal scrolling, sticky desktop sidebar, and themed scrollbars.
- *(For earlier milestone history through PR #31, see `PLANNING/CHANGELOG.md`.)*

## Open Risks & Active Debt
- **Release readiness (Pre-`v0.1.0`):** Linux and Windows OS keyring smoke tests (especially now on `keyring 4.2.0`), macOS Developer ID signing + Hardened Runtime + Apple Notarization, and an interactive in-app backup restore wizard remain pending before tagging `v0.1.0`.
- **Future product features:** Focus-session tracking (`Relatórios → Tempo`) and OS launch-at-login (`Iniciar com o sistema`) remain intentionally disabled until implemented.
- **Repository media footprint:** Historical Playwright visual-audit PNG traces (`evals/traces/task-5/`, `task-9/`, ~14 MB) remain committed for reference comparison; consider moving future visual captures to CI artifacts or Git LFS.

## Immediate Next Steps
1. Merge `chore/upgrade-major-dependencies` into `main` via PR (verifying CI `cargo-deny` passes with `ignore = []`).
2. Smoke-test `cargo tauri dev` and `cargo tauri build` against an existing encrypted database to verify seamless `v5` → `v6` upgrade + encrypted pre-migration snapshot creation.
3. Run Linux/Windows OS keyring smoke tests, configure Developer ID macOS signing/notarization, and tag `v0.1.0`.
