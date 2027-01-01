# ADR 0005: Native macOS Notifications (`UNUserNotificationCenter`) and Ad-Hoc Bundle Signing

- **Status:** Accepted
- **Date:** 2026-12-29

## Context
`tauri-plugin-notification` on macOS delegates to `mac-notification-sys`, which uses the deprecated `NSUserNotificationCenter` API without implementing `userNotificationCenter:shouldPresentNotification:`, never requests OS notification authorization, and discards async delivery errors. Consequently, native banners were suppressed while the app was focused and silently rejected by `usernotificationsd` when the `.app` bundle was only linker-signed (`Info.plist=not bound` with a random binary identifier).

## Decision
- When running inside a macOS `.app` bundle, deliver native notifications from the existing reminder/notification triggers (backed by schema `v4` persistence) directly through `UNUserNotificationCenter` (`objc2-user-notifications` in `src-tauri/Cargo.toml`) with a persistent `UNUserNotificationCenterDelegate`:
  - `willPresentNotification` returns `Banner | List | Sound` so alerts appear both in foreground and background.
  - `didReceiveNotificationResponse` restores the main window and routes to `/notificacoes`.
  - Authorization is requested on startup and checked off the main thread (`async` + `spawn_blocking`), surfacing explicit permission denials in Settings.
- Retain `tauri-plugin-notification` as a fallback for non-bundle runs (`cargo tauri dev`, where `UNUserNotificationCenter` would crash without a `.app` bundle), non-macOS platforms, and unsigned bundles.
- Configure local macOS ad-hoc bundle signing in `src-tauri/tauri.conf.json` (`"signingIdentity": "-"`, `"hardenedRuntime": false`) so `codesign` binds `Info.plist` (`Identifier=com.teteloso.desktop`) for `usernotificationsd`.

## Consequences
- Bundled macOS builds deliver rich native banners reliably whether the window is focused or running in the Menu Bar, and clicking a banner opens the Notifications view.
- Delivery errors and denied OS permissions are surfaced to the user instead of being swallowed silently.

## Risks / Trade-offs
- Ad-hoc signing (`"-"`) is suitable only for local builds; public distribution requires a Developer ID Application certificate, Hardened Runtime entitlements, and Apple Notarization (see `ADR 0009` and `PLANNING/RELEASE.md`).
- Rebuilding an ad-hoc `.app` produces a new `CDHash`, which can cause macOS to re-prompt or reset notification permissions across reinstalls.
- `cargo tauri dev` continues to rely on the `tauri-plugin-notification` fallback (`com.apple.Terminal`), so native `UNUserNotificationCenter` behavior must still be verified on bundled `.app` builds.
- `src-tauri/.cargo/config.toml` also wires `src-tauri/scripts/sign-and-run.sh` as a macOS Cargo runner for optional `APPLE_DEV_IDENTITY` dev-binary signing; bundle signing for `.app` outputs is controlled separately by `tauri.conf.json`.
