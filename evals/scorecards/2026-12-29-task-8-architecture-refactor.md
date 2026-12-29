# Scorecard: Task 08 — Architecture Refactor (Concurrency, Clean Boundaries, UTC `v6` / `jiff` & Asset Hygiene)

## Metadata
- **Date:** 2026-12-29
- **Branch / Commit:** `refactor/architecture-concurrency-utc-and-assets` (branched off `main` @ `41a5198`)
- **Scope / PR:** Task 08 (`A1`–`A9`, `A11`–`A12`, plus `chrono` → `jiff` migration clearing `RUSTSEC-2026-0543` from `src-tauri/deny.toml`)
- **Execution Mode:** Scoped Write Pass

## Observed Facts & Verification Commands

| Check | Command | Result |
| --- | --- | --- |
| Rust format | `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` | Pass |
| Rust clippy | `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | Pass (0 issues) |
| Rust tests | `cargo test --manifest-path src-tauri/Cargo.toml` | Pass (56 passed, 1 ignored — includes UTC/offset `jiff` parsing, dynamic `overdue` on read, `InvalidEvent*` errors, `ListTasks` filtering/pagination, `PRAGMA quick_check` cache hit counter, 8-thread concurrent DB reads, and `v6` UTC paired-column migration) |
| Rust release check | `cargo check --manifest-path src-tauri/Cargo.toml --release` | Pass (2.56s) |
| Domain purity & `chrono` removal | `git grep serde src-tauri/src/domain/` & `git grep chrono src-tauri/src/` | Pass (`DOMAIN SERDE: 0`, `CHRONO REFS: 0`) |
| Rust advisories | `cargo deny check advisories` (`src-tauri/deny.toml` now has `ignore = []`) | `UNVERIFIED` locally (`cargo-deny` not installed locally; zero yanked crates verified locally; full check runs in CI) |
| Frontend lint | `npm --prefix src run lint` (`@biomejs/biome`) | Pass (30 files, 0 errors, 0 warnings) |
| TS typecheck | `npm --prefix src run typecheck` | Pass |
| TS unit tests | `npm --prefix src test` | Pass (4 files, 30 tests passed — includes split endpoint contract tests in both gateways) |
| Frontend build + asset sync | `npm --prefix src run build` (runs `prebuild` → `sync:assets`) | Pass (3 SVGs synced from `public/assets/brand/` to `src/public/assets/brand/`, 9/9 static routes exported) |
| Playwright E2E | `npm --prefix src run test:e2e` | Pass (14 passed in 17.6s — includes `demo-mode-banner` visibility across all 6 screens at `1536×1024` and `1536×535` montage checks) |
| Brand SVG eval | `python3 -m unittest discover -s evals/tests -p 'test_brand_svg.py' -v` | Pass (4 passed — validates single canonical source `public/assets/brand/` + byte-for-byte parity with synced runtime copy) |
| Capabilities manifest | `python3 -c 'import json; cap=json.load(open("src-tauri/capabilities/main.json")); ...'` | Pass (`windows: ["main"]`, 26 permissions) |

- **Evidence paths:**
  - `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/deny.toml`
  - `src-tauri/src/domain/{mod,time,value_objects,notification,calendar_event,task}.rs`
  - `src-tauri/src/application/use_cases.rs`
  - `src-tauri/src/infrastructure/persistence/{encrypted_sqlite,repositories,simulation_seed}.rs`
  - `src-tauri/src/interfaces/{state,dto,commands}.rs`, `src-tauri/src/lib.rs`, `src-tauri/build.rs`, `src-tauri/capabilities/main.json`
  - `src/domain/dashboard-dto.ts`, `src/application/ports/dashboard-gateway.ts`, `src/infrastructure/{dashboard-gateway-factory,tauri-dashboard-gateway*,in-memory-dashboard-gateway*}.ts`, `src/presentation/components/app-shell.tsx`, `src/app/styles.css`, `src/e2e/reference-screens.spec.ts`
  - `infra/brand/sync-public-assets.mjs`, `infra/brand/build-app-icons.mjs`, `evals/tests/test_brand_svg.py`, `src/package.json`, `.gitignore`, `src/.gitignore`
  - `PLANNING/adr/0010-async-db-utc-jiff-and-single-source-assets.md`

## Inferred Causes & Decisions
- **Timezone-safe `v6` migration catch:** Updating `calendar_events.starts_at` and `ends_at` in separate `UPDATE` statements transiently violated `CHECK (datetime(ends_at) > datetime(starts_at))` on negative UTC offsets (e.g., `UTC-03:00`) when `starts_at` shifted forward +3h before `ends_at` was updated. Updating both columns in a single `UPDATE` statement makes `v6` migration safe across all UTC offsets.
- **`chrono` → `jiff 1.1` migration:** Eliminated the unmaintained `chrono` crate completely (`RUSTSEC-2026-0543`), allowing `src-tauri/deny.toml` to return to `ignore = []` with zero ignored advisories.
- **Demo banner placement:** Placed `Modo demonstração` inside the sidebar above `STATUS DO SISTEMA` so it is clearly visible on all 6 routes in browser mode without shifting `.workspace` height or clipping the 1536×1024 Dashboard footer or 1536×535 Notifications montage viewport.
- **Single-source SVG consolidation:** Kept `public/assets/brand/` as the single committed source of truth (preserving `README.md`'s GitHub preview) and untracked duplicate copies under `data/processed/brand/` and `src/public/assets/brand/`, syncing `src/public/assets/brand/` automatically on `predev`/`prebuild`.

## Open Risks & Active Debt
- **Pre-`v0.1.0` platform checks (`UNVERIFIED`):** Linux and Windows OS keyring smoke tests, macOS Developer ID signing + Hardened Runtime + Apple Notarization, and live `cargo tauri dev`/`build` smoke test upgrading an existing `v5` desktop database to `v6` remain manual verification steps.
- **CI `cargo-deny` verification (`UNVERIFIED` locally):** Will be verified automatically by GitHub Actions on the PR with `ignore = []`.
- **Historical PNG traces:** `evals/traces/task-5/` and `evals/traces/task-9/` (~14 MB) remain retained as historical visual-audit artifacts.

## Next Actions
1. Review, commit, and push `refactor/architecture-concurrency-utc-and-assets` and open PR into `main` to confirm green CI (including `cargo-deny` with `ignore = []`).
2. Smoke-test `cargo tauri dev` locally to confirm seamless `v5` → `v6` upgrade on your existing dev database.
3. Complete Linux/Windows keyring checks and macOS Developer ID signing/notarization before tagging `v0.1.0`.
