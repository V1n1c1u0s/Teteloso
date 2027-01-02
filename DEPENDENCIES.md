# DEPENDENCIES.md — teteloso

## Required CLI & System Tools
- **Git** — Version control, GitHub Flow branching, and signed Conventional Commits.
- **Rust & Cargo (stable channel configured via `rust-toolchain.toml`, with `rustfmt` and `clippy`)** — Desktop backend, domain/application layers, Tauri commands, formatting, linting, and tests (`src-tauri/`).
- **Tauri CLI (`^2`)** — Desktop runtime integration, dev runner, and production bundling (`cargo install tauri-cli --version "^2" --locked`).
- **Node.js (`>= 24.0.0`, enforced via `src/package.json` `engines.node`; Node 26 Active LTS used in CI) & npm** — Frontend tooling, lockfile installs (`npm --prefix src ci`), and build scripts (`src/`).
- **Python 3 (`>= 3.10`; Python 3.14 used in CI)** — Brand asset pipeline (`infra/brand/vectorize-mascot.py`) and SVG validation tests (`evals/tests/test_brand_svg.py`).
- **Inkscape (CLI)** — Brand artwork processing (`data/raw/brand/` -> canonical `public/assets/brand/` & gitignored `src/public/assets/brand/`; intermediate `data/processed/brand/*.svg` files are gitignored).
- **FFmpeg (CLI)** — Raw mascot decoding and transparent-background extraction for `infra/brand/vectorize-mascot.py`.

## Application Stack (Tauri 2 + Rust + Next.js)
- **Next.js (`^16.5`) & React (`^19.3`) & TypeScript (`^7.1`, `strict: true`)** — Static-exported desktop UI (`pt-BR`), typed DTOs, and component layer (`src/`).
- **Tauri Frontend API (`@tauri-apps/api`, `^2.13`)** — Typed IPC `invoke` gateway (`src/infrastructure/tauri-dashboard-gateway.ts`) and allowlisted desktop event listeners (`src/infrastructure/notifications-events.ts`).
- **Bundled UI Font** — `@fontsource/inter` (unified UI font across all screens, including Dashboard); zero runtime font CDN required.
- **UI Iconography** — `lucide-react` for consistent vector UI icons.
- **Vitest (`vitest` `^5.1` / `vite` `^8.4`)** — Frontend domain and gateway unit tests (`npm --prefix src test`), enforced in CI.
- **Playwright (`@playwright/test`)** — Development-only browser screenshots and E2E flows (`npm --prefix src run test:e2e`); install Chromium with `cd src && npx playwright install chromium`.
- **Biome (`@biomejs/biome`)** — Fast frontend linter configured in `src/biome.json` (`npm --prefix src run lint`) and enforced in CI.
- **sharp** — Build/dev brand asset optimization (`infra/brand/sync-public-assets.mjs` generating 2× Retina `.webp` runtime derivatives on `predev`/`prebuild`, `node infra/brand/build-clean-lockup.mjs` for transparent lockup composition, `node infra/brand/build-app-icons.mjs` for desktop/tray icons) and reference screenshot comparison (`npm --prefix src run compare:references`).
- **Encrypted SQLite (`rusqlite` `0.44` with `bundled-sqlcipher-vendored-openssl`)** — Local-first persistence with versioned migrations (`v1`–`v6`), UTC RFC 3339 timestamps, fail-closed downgrade guard, encrypted pre-migration snapshots, `CHECK` constraints, cached `PRAGMA quick_check`, and passphrase-protected `sqlcipher_export` backups.
- **OS Credential Store (`keyring` `4.x`)** — Database encryption keys stored via native persistent backends enabled by the default `v1` feature (`apple-native-keyring-store/keychain` on macOS, `windows-native-keyring-store` on Windows, `zbus-secret-service-keyring-store` on Linux with fail-closed `NoDefaultStore` when no Secret Service daemon is running). No plaintext key fallback is supported.
- **Native Desktop Integrations (Rust crates):**
  - `tauri` (`tray-icon`, `image-png`), `tauri-plugin-notification`, and `tauri-plugin-opener` for cross-platform notifications, Menu Bar tray support, and allowlisted external browser opening.
  - macOS-only `objc2`, `objc2-app-kit`, `objc2-foundation`, `objc2-user-notifications`, and `block2` for native `UNUserNotificationCenter` banners, `Cmd+Q` Dock-hiding lifecycle, and runtime transparent Dock icons (`ADR 0005`, `ADR 0006`).
  - Core utilities: `getrandom`, `zeroize`, `uuid` (`v4`), `jiff` (`1.x`, UTC RFC 3339 & system timezone handling), `parking_lot` (non-poisoning mutex), `serde` (wire DTOs only), and `thiserror`.
- **Synthetic Desktop Profile** — Debug-only `TETELOSO_TEST_PROFILE` stores disposable encrypted databases under `src-tauri/target/teteloso-test-profiles/` using the separate OS credential namespace `com.teteloso.desktop.test-profile`. See `infra/simulation/README.md`; normal launches never seed user databases.

## Optional / Operational Tools
- **cargo-deny** — Automated Rust supply-chain checks (`advisories`, `bans`, `licenses`, and `sources`, enforced in CI via `src-tauri/deny.toml`).
- **macOS Dev Cargo Runner (`src-tauri/.cargo/config.toml` → `src-tauri/scripts/sign-and-run.sh`)** — Optional macOS Cargo runner that codesigns dev/test binaries with `com.teteloso.desktop` when `APPLE_DEV_IDENTITY` is set in the environment (no-op passthrough when unset). See `PLANNING/RELEASE.md` for local and production macOS signing/notarization.
- **GPG / SSH Key (e.g., YubiKey)** — Commit signing and Git authentication.
- **OpenCode CLI / AI Agent Runners** — Optional agentic workflow assistants (`src/AGENTS.md` generated by Next.js 16 is intentionally gitignored in favor of root `AGENTS.md`).
