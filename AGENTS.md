# AGENTS.md — teteloso

## Read First
1. `prompts/system/teteloso-architect.md` — Architecture, stack, language, naming, and Git rules.
2. `PICKUP.md` and `PLANNING/PLAN.md` — Current status, active task, and next steps.
3. `DEPENDENCIES.md` — Required CLI tools and system dependencies.

## Key Directories
- `prompts/system/`, `prompts/tasks/`, `prompts/tools/` — System rules, scoped tasks, and tool prompts.
- `data/raw/` & `data/processed/` — Raw inputs and processed/vectorized outputs.
- `public/assets/` — Runtime assets served by Next.js and bundled by Tauri.
- `agents/skills/` & `agents/tools/` — Reusable agent skills and wrappers.
- `infra/` — Automation scripts and pipelines (e.g., `infra/brand/`).
- `evals/tests/`, `evals/traces/`, `evals/scorecards/` — Verification tests, logs, and results.
- `PLANNING/` — `PLAN.md` and `BACKLOG.md`.

## Conventions
- **Language:** English for code, filenames, tests, docs, and commits; Brazilian Portuguese (`pt-BR`) for user-facing UI text.
- **Naming:** `kebab-case` for files and assets; `PascalCase` for React components and types.
- **Git Workflow:** **GitHub Flow** with short-lived branches off `main`, semantic release tags (`vX.Y.Z`), atomic commits, and **Conventional Commits** in English (`feat`, `fix`, `chore`, `refactor`, `test`, `docs`).