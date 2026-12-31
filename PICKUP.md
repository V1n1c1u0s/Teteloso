# Session Pickup — teteloso

## Current Status
- **Active Branch:** `chore/update-minor-dependencies` (branched off `main` at `c1598b4` after PR #32 merged `fix/bounded-scrollable-panels`).
- **Phase:** Routine dependency hygiene complete (`chore/update-minor-dependencies`: minor/patch updates across `src/package-lock.json` and `src-tauri/Cargo.lock`, verified with full frontend and Rust test suites). Ready for PR merge; next milestone is pre-`v0.1.0` platform checks and release packaging.

## Recently Completed
- **`chore/update-minor-dependencies`:** Updated all compatible minor/patch dependencies in `src/package-lock.json` (`next 15.5.31`, `@playwright/test 1.66.1`, `vite 8.4.6`, `@fontsource/inter 6.0.2`, `@types/node 22.20.8`, `@types/react 18.3.33`) and `src-tauri/Cargo.lock` (`tauri 2.13.1`, `tauri-build 2.8.1`, `thiserror 2.0.29`, `uuid 1.30.1`, `serde_json 1.0.158`, plus compatible transitive updates including `cargo-platform 0.3.5` on `rustc 1.101.0`); verified with Biome lint, `tsc --noEmit`, `30/30` Vitest, `next build`, `15/15` Playwright E2E, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` (`56 passed, 1 ignored`).
- **PR #32 (`fix/bounded-scrollable-panels`):** Bounded dynamic list containers across `/tarefas`, `/notificacoes`, Dashboard, `/agenda`, `/relatorios`, and `/configuracoes` with internal scrolling, pinned `.sidebar` to desktop viewport height, added dark/light custom scrollbars, kept the 5-item Dashboard previews intact, and added a `1440×960` Playwright overflow regression test.
- **PR #31 (`fix/macos-dock-tile-icon`):** Rendered transparent macOS Dock and `Cmd+Tab` icons via `NSDockTile` `contentView` and amended `ADR 0006`.
- *(For earlier milestone history through PR #30, see `PLANNING/CHANGELOG.md`.)*

## Open Risks & Active Debt
- **Release readiness (Pre-`v0.1.0`):** Linux and Windows OS keyring smoke tests, macOS Developer ID signing + Hardened Runtime + Apple Notarization, and an interactive in-app backup restore wizard remain pending before tagging `v0.1.0`.
- **Future product features:** Focus-session tracking (`Relatórios → Tempo`) and OS launch-at-login (`Iniciar com o sistema`) remain intentionally disabled until implemented.
- **Repository media footprint:** Historical Playwright visual-audit PNG traces (`evals/traces/task-5/`, `task-9/`, ~14 MB) remain committed for reference comparison; consider moving future visual captures to CI artifacts or Git LFS.

## Immediate Next Steps
1. Merge `chore/update-minor-dependencies` into `main` via PR (verifying CI `cargo-deny` passes with `ignore = []`).
2. Smoke-test `cargo tauri dev` and `cargo tauri build` against an existing encrypted database to verify seamless `v5` → `v6` upgrade + encrypted pre-migration snapshot creation.
3. Run Linux/Windows OS keyring smoke tests, configure Developer ID macOS signing/notarization, and tag `v0.1.0`.
