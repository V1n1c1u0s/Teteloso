# ADR 0003: Inkscape CLI Vectorization and GitHub Flow + Conventional Commits

- **Status:** Accepted
- **Date:** 2026-11-30

## Context
The flame-free cyclops genie mascot needs a clean, transparent `.svg` asset for the `pt-BR` desktop interface, and the repository needs a lightweight Git workflow suited to solo development with AI-assisted execution.

## Decision
- Use **Inkscape CLI** via `infra/brand/` to vectorize raw brand assets from `data/raw/brand/` into transparent `.svg` files in `data/processed/brand/` and sync them to `public/assets/brand/`.
- Adopt **GitHub Flow** with short-lived branches off `main`, semantic version tags (`vX.Y.Z`) for releases, and atomic commits written in **Conventional Commits** (`<type>(<scope>): <summary>`) in English.

## Consequences
- Vector asset generation is scriptable, repeatable, and testable via `evals/tests/`.
- Commit history stays clear and filterable across AI setup, docs, assets, tests, and application code.

## Risks / Trade-offs
- Because Inkscape CLI lacked usable multi-color path tracing in the local environment, the generated `.svg` files embed transparent RGBA PNG artwork rather than editable vector paths *(partially mitigated in `ADR 0010` / PR #35 by generating lightweight 2× Retina `.webp` runtime derivatives in `infra/brand/sync-public-assets.mjs` and gitignoring intermediate `data/processed/brand/*.svg` outputs)*.
- *(Resolved in PRs #12, #29, #37)* Automated CI enforcement is now active in `.github/workflows/ci.yml` covering Rust `fmt`/`clippy`/`test`, `cargo-deny` (`advisories`, `bans`, `sources`), Biome lint, TypeScript `typecheck`/`test`/`build`, `npm audit`, and brand SVG evals.
