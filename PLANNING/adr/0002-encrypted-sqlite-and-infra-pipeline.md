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
- Vendoring SQLCipher and OpenSSL via `rusqlite` increases native compile times and requires ongoing advisory monitoring (CI / `cargo-deny` / Dependabot).
- Loss of the OS keyring entry makes the encrypted database permanently unrecoverable until an explicit encrypted backup/recovery flow is delivered (Task 07).
- Mirroring processed brand assets into both `public/assets/` and `src/public/assets/` introduces asset-duplication drift risk until consolidated into a single build-synced source (Task 08).