# DEPENDENCIES.md — teteloso

## Required CLI & System Tools
- **Git** — Version control, GitHub Flow branching, and signed Conventional Commits.
- **Rust & Cargo (stable, pinned via `rust-toolchain.toml`)** — Desktop backend, domain/application layers, Tauri commands, `rustfmt`, `clippy`, and tests (`src-tauri/`).
- **Tauri CLI (`^2`)** — Desktop runtime integration, dev runner, and production bundling (`cargo install tauri-cli --version "^2" --locked`).
- **Node.js (`>= 22.12.0`, enforced via `src/package.json` `engines.node`) & npm** — Frontend tooling, lockfile installs (`npm --prefix src ci`), and build scripts (`src/`).
- **Python 3** — Brand asset pipeline (`infra/brand/vectorize-mascot.py`) and SVG validation tests (`evals/tests/test_brand_svg.py`).
- **Inkscape (CLI)** — Brand artwork processing (`data/raw/brand/` -> `data/processed/brand/` -> `public/assets/brand/` & `src/public/assets/brand/`).
- **FFmpeg (CLI)** — Raw mascot decoding and transparent-background extraction for `infra/brand/vectorize-mascot.py`.
- **OpenCode CLI** — Agentic coding assistant and repository workflow runner.

## Application Stack (Tauri 2 + Rust + Next.js)
- **Next.js (`^16.5`) & React (`^19.3`) & TypeScript (`^7.1`, `strict: true`)** — Static-exported desktop UI (`pt-BR`), typed DTOs, and component layer (`src/`).
- **Bundled UI Fonts** — `@fontsource/inter` (primary UI font) and `@fontsource/barlow-condensed` (Dashboard display accents); zero runtime font CDN required.
- **UI Iconography** — `lucide-react` for consistent vector UI icons.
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
- **cargo-deny** — Automated Rust supply-chain checks (`advisories`, `bans`, and `sources`, enforced in CI via `src-tauri/deny.toml`).
- **GPG / SSH Key (e.g., YubiKey)** — Commit signing and Git authentication.
