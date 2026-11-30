# Task: Vectorize Mascot to SVG with Inkscape CLI and Integrate into Dashboard

## Context
Project: **teteloso** (Next.js + TypeScript + Tauri).
Goal: Convert the flame-free cyclops genie mascot image into a clean, transparent `.svg` asset using **Inkscape CLI** via `infra/` and integrate it into the application dashboard following the repository's AI development structure and architecture.

## Source & Target Paths
- Raw source asset: `data/raw/brand/brand-mascot-genie-no-flames.jpg` (fallback: inspect `data/raw/brand/` for the flame-free genie file)
- Processed output asset: `data/processed/brand/brand-mascot-genie.svg`
- App public asset (synced for Next.js/Tauri): `public/assets/brand/brand-mascot-genie.svg`
- Infrastructure pipeline script: `infra/brand/vectorize-mascot.sh` (or `.py` if preferred for cross-platform handling)
- Agent skill/tool definition: `agents/skills/brand-vectorization.md` and/or `agents/tools/`
- Tests & scorecards: `evals/tests/test_brand_svg.py` (or `.sh`/`.ts`) and `evals/scorecards/`
- Project tracking files: `DEPENDENCIES.md`, `PLANNING/PLAN.md`, `PLANNING/BACKLOG.md`, `PICKUP.md`

## Requirements
1. **Environment & Dependency Check**
   - Verify that `inkscape` is available in `PATH` (`inkscape --version`).
   - Record `inkscape` (and any auxiliary CLI tools used) in `DEPENDENCIES.md`.

2. **Inkscape CLI Vectorization Pipeline (`infra/brand/`)**
   - Create a deterministic, repeatable script at `infra/brand/vectorize-mascot.sh` (or `.py`) that reads from `data/raw/brand/`, outputs `data/processed/brand/brand-mascot-genie.svg`, and copies/syncs the validated file to `public/assets/brand/brand-mascot-genie.svg`.
   - Ensure the output `.svg` has a genuinely transparent background (strip any full-canvas dark background rectangle/path) while preserving the genie's silhouette, turban, jewel, single eye, and proportions without flames.
   - If the installed Inkscape CLI version lacks a direct flag for multi-color bitmap tracing, implement a clean, self-contained fallback inside `infra/brand/` and document any manual node/curve inspection required.

3. **Agent Skill / Tool Registration (`agents/`)**
   - Document the reusable workflow in `agents/skills/` (and register any wrapper in `agents/tools/`) so future asset updates reuse `infra/brand/` consistently.

4. **Dashboard Integration**
   - Locate the dashboard and brand components (`BrandMascot` / `BrandLockup` or equivalent header/sidebar/card components) in the Next.js codebase.
   - Integrate `brand-mascot-genie.svg` cleanly with proper sizing, accessibility (`alt` / `aria-label`), and compatibility with both Next.js and Tauri builds.
   - Enforce naming conventions: `kebab-case` for asset files, `PascalCase` for React components.

5. **Verification, Evals & Handoff**
   - Add automated validation in `evals/tests/` checking that `data/processed/brand/brand-mascot-genie.svg` and `public/assets/brand/brand-mascot-genie.svg` exist, contain valid SVG/XML markup (`<svg`, `<path` or `<g`), have non-zero size, and do not retain the solid dark backdrop.
   - Log the run results in `evals/scorecards/`.
   - Update `PLANNING/PLAN.md`, `PLANNING/BACKLOG.md`, and `PICKUP.md` with completed work, any visual review notes, and next steps.

## Constraints
- Do not modify unrelated dashboard logic or styling.
- Do not leave untracked temporary files in the repository.
- Report exact commands executed, files created/modified, and any manual visual checks recommended.