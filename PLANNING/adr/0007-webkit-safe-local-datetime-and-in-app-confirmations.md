# ADR 0007: WebKit-Safe Local Date/Time Controls and In-App Confirmation Dialogs

- **Status:** Accepted
- **Date:** 2026-12-29

## Context
Running the Next.js frontend inside Tauri's macOS WKWebView exposed two native browser API incompatibilities (addressed in PRs #4 and #6): `window.confirm()` does not reliably present confirmation dialogs in WKWebView (blocking task, event, and notification deletions), and `<input type="datetime-local">` intermittently reports WebKit `badInput` validation errors when a user edits only the time component without re-selecting the date.

## Decision
- Replace all `window.confirm()` calls with a reusable, accessible in-app `ConfirmDialog` component across Tasks, Agenda, and Notifications.
- Replace `<input type="datetime-local">` across task and calendar event forms with a synchronized `DateTimeFields` component composed of native `type="date"` and `type="time"` inputs backed by deterministic local date/time helpers (`src/domain/date-time.ts`) and consistent local ISO timestamp parsing in Rust.

## Consequences
- Destructive confirmations and date/time editing behave consistently across WKWebView, Chromium (Playwright E2E), and standard browsers without silent form rejections.
- Future timestamp standardization (e.g., migrating persisted dates to UTC per Task 08) remains localized to the shared date/time helpers and Rust DTO boundary.

## Risks / Trade-offs
- Maintaining a custom `DateTimeFields` wrapper and `ConfirmDialog` adds UI surface area (focus management, keyboard dismissal, and input synchronization) compared to native browser primitives.
- *(Resolved in `ADR 0010` / Task 08)* Persisted timestamps were subsequently migrated from local naive strings to UTC RFC 3339 (`v6`, `jiff`) while preserving local date/time editing in `DateTimeFields`.

