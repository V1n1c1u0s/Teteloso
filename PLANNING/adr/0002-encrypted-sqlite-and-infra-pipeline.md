# ADR 0002: Encrypted SQLite Storage and `infra/` Automation Layout

- **Status:** Accepted
- **Date:** 2026-11-30

## Context
Personal productivity data and system telemetry stored locally on disk must remain protected at rest, evolve safely via schema migrations, and have repeatable automation scripts organized cleanly.

## Decision
- Use an **encrypted SQLite** database managed through versioned migrations (starting at `v1`) inside the Rust infrastructure layer, rejecting invalid encryption keys on startup.
- Centralize automation, asset conversion, and operational scripts under `infra/` (for example, `infra/brand/`) rather than creating ad-hoc `pipeline/` folders.
- Keep raw inputs in `data/raw/`, intermediate/processed artifacts in `data/processed/`, and runtime bundled assets in `public/assets/`.

## Consequences
- Local data stays encrypted at rest and schema changes are reproducible across environments.
- Scripts have a predictable home in `infra/`, while validation tests live in `evals/tests/` with results in `evals/scorecards/`.

## Risks / Trade-offs
- Vendoring SQLCipher and OpenSSL via `rusqlite` increases native compile times and requires ongoing advisory monitoring (enforced via `.github/workflows/ci.yml`, `src-tauri/deny.toml`, and `.github/dependabot.yml`).
- *(Mitigated in `ADR 0009` / Task 07 & PR #38)* Loss of the OS keyring entry still makes the primary DB unrecoverable without a backup, so passphrase-protected `sqlcipher_export` backups and CLI recovery procedures were added.
- *(Resolved in `ADR 0010` / Task 08 & PR #35)* Asset duplication drift was eliminated by making `public/assets/brand/` the single committed SVG source, gitignoring `data/processed/brand/*.svg` and `src/public/assets/brand/`, and auto-syncing SVGs + 2× WebP derivatives via `infra/brand/sync-public-assets.mjs`.
