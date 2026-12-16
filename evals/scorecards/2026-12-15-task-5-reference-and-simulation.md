# Task 5 — Reference Screens and Daily-Use Simulation

## Result

Implemented the reference-oriented screen layouts and added an isolated encrypted Tauri test profile with deterministic synthetic data. The normal consumer database remains unseeded.

## Reference comparison evidence

Reference sources:

- `data/raw/ui/teteloso_interface.png` — Dashboard
- `data/raw/ui/teteloso_task_interface.png` — Tarefas
- `data/raw/ui/teteloso_agenda_interface.png` — Agenda
- `data/raw/ui/teteloso_screens.png` — Notifications, Reports, and Settings montage

Playwright captured all six routes at 1536×1024 with a fixed browser clock. Composite-specific captures were also made for Notifications at 1536×535 and Reports/Settings at 1536×960, then resized to the 768×478 montage regions for visual side-by-side review.

Evidence is retained in `evals/traces/task-5/`:

- `captures/dashboard.png`, `captures/tasks.png`, `captures/agenda.png`
- `captures/notifications.png`, `captures/notifications-montage-viewport.png`
- `captures/reports.png`, `captures/reports-montage-viewport.png`, `captures/reports-at-montage-scale.png`
- `captures/settings.png`, `captures/settings-montage-viewport.png`, `captures/settings-at-montage-scale.png`
- `reference-crops/notifications.png`, `reference-crops/reports.png`, `reference-crops/settings.png`

### Screen review

- **Dashboard:** shared shell, four KPI cards, history-backed performance chart, completion gauge, task overview, category donut, calendar/upcoming tasks, and notifications panel are present. The chart reads persisted task history; it does not draw invented series.
- **Tarefas:** table, status filters/counts, priority and deadline columns, progress updates, edit/delete controls, inline create panel, statistics, upcoming tasks, tags, and categories are present and use persisted fields.
- **Agenda:** weekly time grid with current-time line, month/day/week modes, selected-event details, persisted event create/edit/delete, reminders stored with events, upcoming-events list, and mini-calendar are present.
- **Notificações:** KPI strip with current-data sparklines, filters, sort, details, per-item mark-read, and delete are present. Counts match the actual notifications.
- **Relatórios:** report tabs, current KPIs, category donut, recent activity, and a chart built from recorded history are present. The Tempo tab explicitly shows no data until focus sessions exist.
- **Configurações:** reference tabs, two-column General/Appearance/About panels, and the flame-free `brand-mascot-genie.svg` are present. Unavailable native integrations and update checks are disabled and explained.

The screenshots were manually reviewed against the raw images and also measured with a diagnostic pixel comparison; the percentages are not treated as a pass/fail threshold, and no claim of mathematically pixel-identical rendering is made. The lower Reports and Settings source images are montage crops and were compared at their montage scale.

The reproducible `npm run compare:references` pixel comparison uses a 32-RGB threshold as a diagnostic (not as a pass/fail criterion). Latest results:

| Screen | Compared dimensions | Pixels differing by >32 RGB | Mean absolute channel error |
| --- | ---: | ---: | ---: |
| Dashboard | 1536×1024 | 14.14% | 15.05 |
| Tarefas | 1536×1024 | 14.71% | 15.59 |
| Agenda | 1536×1024 | 14.42% | 15.39 |
| Notificações | 1536×535 | 16.01% | 16.55 |
| Relatórios | 768×478 montage crop | 19.84% | 19.08 |
| Configurações | 768×478 montage crop | 16.72% | 17.14 |

The raw metric output is `evals/traces/task-5/visual-comparison.json`; cropped source regions and captures are retained beside it.

## Database and simulation

- Migration v1 remains unchanged. Migrations v2–v3 add task priority/tags, calendar events, task history, and notification categories.
- Debug-only `TETELOSO_TEST_PROFILE=<name>` selects `src-tauri/target/teteloso-test-profiles/<name>/teteloso.sqlite3`. Its key uses the separate OS credential service `com.teteloso.desktop.test-profile`, not the production entry.
- `TETELOSO_TEST_SEED=1` idempotently inserts 42 fictional tasks, 16 events (including an overlapping pair), 8 notifications, history records, and a test backup. `TETELOSO_TEST_CLOCK` supplies repeatable business time. `TETELOSO_TEST_RESET=1` can remove only the validated named profile.
- A Tauri dev launch with `task5-final-v3` completed. The explicit profile verifier passed and confirmed seeded row counts, schema version 3, and SQLCipher integrity.
- Rust persistence tests also seed a temporary encrypted database, create/update events and tasks, advance the fixed clock across a due date, reopen the database, check aggregates/history/read state, and run `PRAGMA integrity_check`.

Runbook: `infra/simulation/README.md`.

## Remaining reference-dependent gaps

- The references show 28 hours of focus time; the app has no focus-session model or timer yet. Reports displays an explicit no-data value instead of fabricating hours. Add persisted focus sessions and start/stop controls before claiming this part matches.
- Calendar event reminder offsets are persisted and displayed, but are not yet delivered as native scheduled notifications.
- Startup-with-system, minimize-to-tray, and update-check controls are disabled because the required native integrations do not exist yet.
- The reference sidebar shows network/server status. Teteloso is local-first and has no network server telemetry, so the UI reports local execution/connection instead of claiming remote ONLINE/ESTÁVEL state.
- Playwright drives the browser fallback; desktop Tauri profile startup and encrypted persistence are verified separately. Full interaction automation inside the native WebView is still a follow-up.

## Verification

- `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` — passed.
- `cargo test --manifest-path src-tauri/Cargo.toml` — 35 passed, 1 ignored (manual desktop-profile verifier).
- `cargo check --manifest-path src-tauri/Cargo.toml --all-targets` — passed.
- `npm run typecheck` — passed.
- `npm test` — 9 passed.
- `npm run test:e2e` — 13 passed, including all six 1536×1024 route captures, responsive overflow, task CRUD/progress/navigation, fixed-clock overdue rollover, event CRUD, notification filters/read/delete, and settings persistence.
- `npm run build` — passed.
- `python3 -m unittest evals.tests.test_brand_svg` — 3 passed.
- `TETELOSO_VERIFY_PROFILE=task5-final-v3 cargo test --manifest-path src-tauri/Cargo.toml verifies_the_explicit_desktop_test_profile_database -- --ignored` — passed against the isolated encrypted desktop profile.
