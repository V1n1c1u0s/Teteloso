# Task 05: Match the UI References and Simulate Daily Use Safely

## Objective

Reproduce every application screen exactly as shown in the supplied UI references at the reference viewport, verify the result with screenshots, then exercise the app with realistic synthetic data in an isolated test database to discover and fix defects.

Treat the supplied references as the design specification—not inspiration. Do not redesign, omit, relocate, rename, or substitute visible elements without first documenting a genuine platform or data constraint and getting approval.

This task must deliver working screens and repeatable tests. Do not render reference PNGs as screen backgrounds or present static screenshots as a functional UI.

## Read Before Coding

Read and follow:

- `AGENTS.md`
- `prompts/system/teteloso-architect.md`
- `PICKUP.md`
- `PLANNING/PLAN.md`
- `PLANNING/BACKLOG.md`
- `DEPENDENCIES.md`
- `prompts/tasks/03-connect-dashboard-to-persistence.md`
- `prompts/tasks/04-build-tasks-window-and-task-creation.md`
- All images in `data/raw/ui/`
- `src/domain/dashboard-dto.ts`
- `src/presentation/components/app-shell.tsx`
- `src/presentation/components/dashboard.tsx`
- `src/presentation/components/tasks-page.tsx`
- `src/presentation/components/secondary-screens.tsx` (if present)
- `src-tauri/src/infrastructure/persistence/migrations/`
- `src-tauri/src/infrastructure/persistence/repositories.rs`
- `src-tauri/src/lib.rs`
- The existing browser gateway, Tauri gateway, and tests

Inspect the current branch and working tree first. Preserve unrelated work. Do not assume implementation notes or prior completion claims are accurate; compare the running application to the source references yourself.

## Authoritative Design References

Use these files as the source of truth for the named screens:

- `data/raw/ui/teteloso_interface.png` — Dashboard
- `data/raw/ui/teteloso_task_interface.png` — Tarefas
- `data/raw/ui/teteloso_agenda_interface.png` — Agenda
- `data/raw/ui/teteloso_screens.png` — Notifications, Reports, and Settings. This is a composite image: identify and compare each sub-screen separately.

The standalone Dashboard, Tarefas, and Agenda references are 1536 × 1024 pixels. `teteloso_screens.png` is a montage: Notifications occupies the upper full-width panel; Reports and Settings occupy separate lower half-width panels. Crop those three regions before visual comparison, preserve their internal proportions, and account for the montage scale when comparing with full-window route screenshots. At the 1536 × 1024 app viewport, match the reference composition, panel positions and proportions, visible information hierarchy, spacing, control styles, colors, typography, icons, labels, and brand assets exactly. In particular:

- Preserve the shared sidebar, selected navigation state, top bar, system-status card, profile area, and reference-specific navigation labels/order.
- Reproduce each screen's major panels and their relative placement. Examples include the Agenda weekly time grid, event detail pane, upcoming-events list and mini-calendar; the Notifications KPI strip, filters/list and detail pane; the Reports KPI/chart/category/activity layout; the Settings tabs and two-column General/Appearance/About layout; and the Tasks list, create panel, statistics, upcoming tasks and tags/categories area.
- Use the brand asset that the reference actually shows in each location. Use `public/assets/brand/brand-mascot-genie.svg` for the Settings About mascot. Do not substitute the lockup or a raw JPEG there.
- Keep the visual structure responsive at narrower widths without compromising the reference layout at its target viewport.
- Keep all user-facing text in Brazilian Portuguese (`pt-BR`).

Do not claim visual fidelity based only on code review or a successful build. Capture screenshots of the running app at the reference viewport, compare them against the references, make corrections, and retain or report the comparison evidence. Use per-screen crops for `teteloso_screens.png` so each screen is compared to the correct region.

## Data and Persistence Findings to Resolve

At task start, the encrypted SQLite v1 schema stored tasks and notifications but did not model all data visible in the references. Inspect the current migrations and confirm the gaps before implementation. In particular, the references may require persisted task priority/tags, calendar events, notification categories, and task-activity history for reports.

- If the reference requires a real field or entity that does not exist, implement it through domain/application/repository/gateway layers and add a safe, versioned migration (`v2+`). Never edit or replace migration v1 in place.
- Keep SQL out of Tauri commands and UI components; keep domain rules independent of Tauri and SQLite.
- Keep DTOs and Rust serialization aligned, including `camelCase` frontend contracts.
- Do not make up historical chart points, event records, priorities, or tags in the production UI. Store and display real values, or show a clear empty/unavailable state when there is genuinely no data.
- If an item cannot be implemented safely within scope, report the exact blocker and propose the smallest follow-up instead of silently changing the reference.

## Safe Synthetic Test Database

Create a repeatable **development/test-only** data profile that represents realistic daily use. The app is local-first; do not invent real consumers or use anyone's private information. Use fictional Portuguese task/event/notification content only.

### Isolation and safety requirements

- Never seed, reset, truncate, or overwrite a normal user database during ordinary startup, release builds, or production use.
- Never copy real consumer data into fixtures, logs, screenshots, traces, or tests.
- Run desktop simulations against a dedicated, disposable app-data directory/database with an unmistakable test identity. Fail closed if the test profile resolves to the normal user app-data path.
- Require an explicit opt-in test/development profile or command to seed. A plain app launch must remain empty for a new user and must preserve all existing user rows.
- Keep SQLCipher enabled. Do not hard-code, print, commit, or reuse the production encryption key. For a disposable test database, use a test-only key mechanism isolated from the normal keychain entry; delete only the explicitly identified test profile when cleanup is requested.
- Make seeding deterministic and repeatable. Re-running a seed must not create duplicate records. Reset may affect only the disposable test database and must verify its path/profile before deleting anything.
- Keep browser mock fixtures separate from Tauri database fixtures. Do not mistake `dashboardSeed` or mock data for persisted desktop data.

### Fixture coverage

Seed a representative, internally consistent dataset (roughly 30–60 fictional tasks, several categories/tags, a range of calendar events and notifications) sufficient to exercise dense and empty UI states. Keep fixture count adjustable and deterministic. Include cases for:

- New, in-progress, completed, and overdue tasks with valid progress/status/deadline combinations.
- No due date, due today, future dates across several days/weeks, and past deadlines.
- Progress boundaries 0%, 1%, 99%, and 100%; status must follow the domain rules at the fixture clock.
- Short/long titles and descriptions, accented Portuguese text, multiple categories/tags, and Unicode content.
- Events at different hours/days, overlapping events if supported, and a day/week with no events.
- Read/unread notifications spanning supported severities, recent/older timestamps, and long messages.
- Empty database, one-record database, and large-enough lists for overflow, scrolling, filtering, and summary calculations.
- Any new fields/entities added to meet the references, including values that test validation and uniqueness constraints.

Use a fixed, injected clock for automated fixtures and daily simulations; do not make assertions depend on the real wall clock. Make visible date labels consistent with the selected test clock and `pt-BR` locale. Do not store screenshots' sample data as production defaults.

## Daily-Use Simulation and Defect Detection

Build a repeatable test workflow (desktop E2E where supported; otherwise the existing test harness plus a documented local runbook) that exercises representative use over multiple simulated days. It should cover at minimum:

1. Launch a fresh isolated profile; verify loading, empty states, database health, and no crashes.
2. Seed synthetic data; restart/reopen; verify rows persist and dashboard, task, agenda, notification, and report screens agree.
3. Search, sort, filter, navigate between all screens, select calendar dates/events, and inspect notification details.
4. Create tasks/events using valid and invalid input; verify validation, persistence, and related notifications.
5. Update task progress through boundary values and completion; verify status rules, dashboard metrics, categories, upcoming items, and reports refresh.
6. Advance the injected clock across due dates; verify overdue transitions, agenda placement, notification behavior, and date formatting.
7. Mark notifications read; verify counts and selected details update and persist after restart.
8. Exercise empty results, long content, narrow viewport, keyboard navigation, focus states, and dialog escape/submit behavior.
9. Reopen the same test profile after each simulated day and verify there are no duplicate seeds, orphaned records, inconsistent aggregates, or lost writes.

On failures, capture actionable diagnostics: route, test profile ID/path (never the encryption key), simulated time, steps, expected/actual result, console/runtime errors, and relevant database integrity assertions. Do not log secrets or private user data. Fix defects found within scope and rerun the failing scenario.

## Verification

Run and report results accurately:

- `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`
- `cargo test --manifest-path src-tauri/Cargo.toml`
- `cargo check --manifest-path src-tauri/Cargo.toml --all-targets`
- `npm run typecheck` from `src/`
- `npm test` from `src/`
- `npm run build` from `src/`
- `python3 -m unittest evals.tests.test_brand_svg`
- The visual screenshot comparison and daily-use E2E/simulation commands
- Database integrity and test-profile isolation checks

Do not add a second test framework if an adequate harness already exists. If a minimal browser/E2E tool is genuinely required, justify it, isolate its configuration, and document how to run it.

## Completion Criteria

- Each route matches its corresponding reference at 1536 × 1024, verified through screenshot comparison; any unavoidable deviation is documented with its concrete constraint and proposed resolution.
- Shared shell/navigation and all visible controls match the references and are functional or clearly disabled for a documented reason.
- Required data is backed by the domain/application/persistence layers; any schema additions use safe versioned migrations.
- A deterministic synthetic test profile can seed, simulate multi-day usage, reopen, and reset without touching production/user data.
- Automated tests cover key user workflows, empty/boundary/error cases, persistence, aggregates, and reference-specific behavior.
- The normal new-user desktop database remains empty; standard startup never inserts demo/test data.
- All relevant verification passes, or environment-specific failures and blockers are reported honestly.

## Completion Report

Report the screen-by-screen comparison, files/migrations changed, fixture profile isolation approach, seed/reset commands, simulation/E2E scenarios, diagnostics/defects found and fixed, all commands/results, residual visual/data gaps, and any security constraints. Update `PICKUP.md`, `PLANNING/PLAN.md`, and `PLANNING/BACKLOG.md` with completed work and follow-ups. Do not commit or push unless explicitly requested.
