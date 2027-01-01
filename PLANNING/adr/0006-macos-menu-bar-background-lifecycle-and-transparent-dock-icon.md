# ADR 0006: macOS Menu Bar Background Lifecycle, `Cmd+Q` Dock Hiding, and Transparent Dock Icon

- **Status:** Accepted (Amended 2027-01-01)
- **Date:** 2026-12-29

## Context
Scheduled task and calendar notifications must continue firing even after the user closes or dismisses the main window. On macOS, Tauri's default app menu binds `Cmd+Q` to `PredefinedMenuItem::quit` (`[NSApp terminate:]`), which terminates the process immediately because `tao` does not implement `applicationShouldTerminate:`. Separately, Tauri only calls `NSApplication.setApplicationIconImage` in development (`#[cfg(all(dev, target_os = "macos"))]`), and on macOS 26+ (Tahoe / macOS 27) even runtime `setApplicationIconImage` alone still leaves bundled `.app` icons wrapped inside an opaque white/gray squircle plate in the Dock and `Cmd+Tab` App Switcher unless rendered via a custom `NSDockTile` content view.

## Decision
- Add a macOS Menu Bar tray icon (`tray-icon` feature) with `show_menu_on_left_click(true)` so both left and right clicks open the options menu (`Abrir teteloso`, `Ver notificações`, `Sair do teteloso`) without automatically restoring the window or Dock icon.
- Keep `WindowEvent::CloseRequested` hiding the main window while leaving the Dock icon intact when `minimize_to_tray` is enabled.
- Intercept `Cmd+Q` (replacing the default Quit item in the macOS app menu), Dock Quit (`applicationShouldTerminate:` attached dynamically to the `NSApplication` delegate via `objc2::ffi::class_addMethod`), and `RunEvent::ExitRequested`: when `minimize_to_tray` is enabled and exit was not requested from the Menu Bar, hide the window and switch to `ActivationPolicy::Accessory` to remove the app from the Dock while keeping background notifications alive.
- Restore `ActivationPolicy::Regular`, re-apply the transparent Dock icon, activate the app, and show the window only when the user chooses an open action (`Abrir teteloso`, `Ver notificações`, Dock `Reopen`, or clicking a native notification); only `Sair do teteloso` (or `minimize_to_tray = false`) terminates the process.
- Generate full-size transparent mascot icons via `infra/brand/build-app-icons.mjs` and, in `apply_macos_dock_icon()` on `RunEvent::Ready` (and on return to `Regular`), both call `NSApplication.setApplicationIconImage` and attach a custom `NSImageView` (scaled proportionally to `dockTile.size()`) to `app.dockTile().setContentView(...)` followed by `dockTile.display()`. This keeps the running Dock tile and `Cmd+Tab` App Switcher icon transparent at full mascot scale in release `.app` bundles on macOS 26/27.

## Consequences
- Users can clear **teteloso** from the Dock via `Cmd+Q` while keeping background reminders active, and explicitly quit from the Menu Bar whenever needed.
- The running Dock and `Cmd+Tab` App Switcher icon matches the transparent, full-size mascot design in both debug and release `.app` builds.

## Risks / Trade-offs
- Dynamically attaching `applicationShouldTerminate:` via `objc2::ffi::class_addMethod` relies on `tao`'s `NSApplicationDelegate` not implementing that selector; if a future Tauri/`tao` or AppKit update adds a built-in implementation or changes delegate ownership, `class_addMethod` returns `false` (logged to `stderr` since PR #37 / `SEC-11`) and this hook must be migrated to Tauri's native lifecycle API. Both the terminate hook and the `UNUserNotificationCenterDelegate` click callback wrap Rust closures in `std::panic::catch_unwind` to prevent unwinding across Objective-C frames.
- Returning `NSTerminateCancel` from `applicationShouldTerminate:` without checking macOS logout/restart AppleEvents can block system shutdown unless the user quits from the Menu Bar (known follow-up debt if unattended restarts become an issue).
- Runtime `NSApplication.setApplicationIconImage` and `NSDockTile.contentView` only apply to the Dock and `Cmd+Tab` switcher while the process is running; Finder, `.dmg` installers, Spotlight, Notification Center, and unlaunched Dock tiles remain subject to macOS `IconServices` `.icns` squircle framing.
