# AGENTS.md — teteloso

## Read First
1. `prompts/system/teteloso-architect.md` — Canonical architecture, stack, language, naming, delegation, and Git rules.
2. `PICKUP.md`, `PLANNING/PLAN.md`, and `PLANNING/BACKLOG.md` — Current status, roadmap, and active backlog.
3. `PLANNING/adr/` — Accepted Architecture Decision Records (`0001`–`0007+`); read only ADRs relevant to the active task.
4. `DEPENDENCIES.md` — Required CLI tools, runtimes, and stack prerequisites.

## Key Directories
- `prompts/system/` & `prompts/tasks/` — System rules, scoped task briefs, and `prompts/tasks/task-brief-template.md`.
- `data/raw/` & `data/processed/` — Unprocessed source inputs and processed brand outputs.
- `src/public/assets/` & `public/assets/` — Runtime brand assets (`src/public/assets/` is served by Next.js and bundled by Tauri; mirrored with `public/assets/` until Task 08 consolidation).
- `infra/` — Automation scripts and pipelines (`infra/brand/`, `infra/simulation/`).
- `evals/tests/`, `evals/traces/`, `evals/scorecards/` — Verification tests, trace outputs, and scorecards (`evals/scorecards/scorecard-template.md`).
- `PLANNING/` — `PLAN.md`, `BACKLOG.md`, `CHANGELOG.md`, and `adr/`.

## Quick Rule Summary
- **Canonical rules** live in `prompts/system/teteloso-architect.md` (English for code/docs/commits, `pt-BR` for UI copy, `kebab-case` files, `PascalCase` components/types, GitHub Flow + Conventional Commits).
- **Scoped execution:** Load only the active task brief under `prompts/tasks/` and relevant ADRs; never commit or push unless explicitly requested.
