# Task XX: <Concise Imperative Title>

## Execution Mode
- **Mode:** `Scoped Write Pass` *(or `Read-Only Audit` — do not edit, create, or delete files in audit mode)*
- **Branch Base:** Short-lived branch off `main` (e.g., `feat/<scope>` or `fix/<scope>`)

## Objective
State the user-visible or architectural outcome in 2–4 sentences.

## Read Before Coding
List only the minimal files and ADRs required for this task:
- `AGENTS.md`
- `prompts/system/teteloso-architect.md`
- `PICKUP.md`
- Relevant `PLANNING/adr/XXXX-*.md`
- Exact source/test files in scope

## Current State
Bullet verified facts (with file paths) describing the repository before this task begins.

## Scope
Numbered, concrete deliverables bounded to this task.

## Non-Goals
Explicitly list adjacent refactors, UI redesigns, schema edits, or dependency additions that must NOT be done here.

## Stop Conditions & Rollback
- Stop and report if an expected prerequisite migration, ADR number, or command contract conflicts with `main`.
- Never weaken SQLCipher encryption, bypass OS keyring protection, or seed production user databases.
- Preserve unrelated working-tree modifications; never run destructive git resets (`git reset --hard`, `git checkout --`) on user changes.

## Git & Authority Boundaries
- Do not commit, amend, tag, or push unless explicitly requested.
- Keep diffs strictly scoped to the task's files; follow Conventional Commits in English when asked to commit.

## Tests & Verification Gate
List exact commands to run (Rust, TypeScript, Playwright, Python evals) and new tests required.
Report exact command outputs; mark any unexecuted check `UNVERIFIED` with the concrete blocker.

## Completion Report
Summarize changed files, verification results, and open risks/follow-ups. Update `PICKUP.md`, `PLANNING/PLAN.md`, and `PLANNING/BACKLOG.md`. For security, persistence, UI fidelity, or native FFI changes, add a scorecard under `evals/scorecards/` using `evals/scorecards/scorecard-template.md`.
