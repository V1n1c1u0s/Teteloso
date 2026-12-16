# DEPENDENCIES.md — teteloso

## Required CLI & System Tools
- **Git** — Version control, branch workflow, and commit history.
- **Inkscape (CLI)** — Vectorization of raw brand artwork (`data/raw/brand/`) into transparent `.svg` files (`data/processed/brand/` -> `public/assets/brand/`).
- **FFmpeg (CLI)** — Decode raw mascot images for the Inkscape SVG fallback and transparent-background processing.
- **Python 3** — Pipeline helpers (`infra/`) and validation tests (`evals/tests/`).
- **OpenCode CLI** — Agentic coding assistant and repository workflow runner.

## Application Stack (Tauri + Rust + Next.js)
- **Rust & Cargo** — Desktop backend, domain/application layers, Tauri commands, and tests (`src-tauri/`).
- **Tauri CLI** — Desktop runtime integration, dev runner, and production bundling.
- **Node.js & npm/pnpm** — Frontend tooling and build scripts (`src/`).
- **Next.js & TypeScript** — Desktop dashboard UI (`pt-BR`), typed DTOs, and component layer.
- **Barlow Condensed (`@fontsource/barlow-condensed`)** — Bundled local UI font used by the reference styles; no runtime font CDN required.
- **Playwright (`@playwright/test`)** — Development-only browser screenshots and E2E flows (`cd src && npm run test:e2e`); install the Chromium browser with `cd src && npx playwright install chromium`.
- **sharp** — Development-only cropping, resizing, and pixel-difference summaries for screenshots (`cd src && npm run compare:references`).
- **Encrypted SQLite** — Local-first persistence with versioned migrations (`v1+`) and startup key validation.
- **OS credential store** — Database encryption keys are stored with the platform keychain/credential manager (Apple Keychain, Windows Credential Manager, or persistent Secret Service on Linux). Enable `keyring`'s native persistent backend for each target; its mock backend is not acceptable for app builds. No plaintext key fallback is supported.
- **Synthetic desktop profile** — Debug-only `TETELOSO_TEST_PROFILE` stores test databases under `src-tauri/target/teteloso-test-profiles/` and uses a separate OS credential-store namespace. See `infra/simulation/README.md`; normal launches never seed user databases.
- **Rust crates** — `keyring` (Apple `apple-native`, Windows `windows-native`, Linux `linux-native-sync-persistent` + `crypto-rust`) for OS-backed credentials, `getrandom` for initial key generation, `zeroize` for clearing the startup key buffer, `uuid` for collision-resistant task/notification IDs, and `chrono` for local date formatting and task deadline rules.

## Optional / Operational Tools
- **GPG / SSH Key (e.g., YubiKey)** — Commit signing and Git authentication.
