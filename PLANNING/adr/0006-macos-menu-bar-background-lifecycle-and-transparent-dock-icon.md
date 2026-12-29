# ADR 0006: macOS Menu Bar Background Lifecycle, `Cmd+Q` Dock Hiding, and Transparent Dock Icon

- **Status:** Accepted
- **Date:** 2026-12-29

## Context
Scheduled task and calendar notifications must continue firing even after the user closes or dismisses the main window. On macOS, Tauri's default app menu binds `Cmd+Q` to `PredefinedMenuItem::quit` (`[NSApp terminate:]`), which terminates the process immediately because `tao` does not implement `applicationShouldTerminate:`. Separately, Tauri only calls `NSApplication.setApplicationIconImage` in development (`#[cfg(all(dev, target_os = "macos"))]`), causing release `.app` bundles on macOS Tahoe to wrap transparent `.icns` artwork inside an opaque system plate.

## Decision
- Add a macOS Menu Bar tray icon (`tray-icon` feature) with `show_menu_on_left_click(true)` so both left and right clicks open the options menu (`Abrir teteloso`, `Ver notificações`, `Sair do teteloso`) without automatically restoring the window or Dock icon.
- Keep `WindowEvent::CloseRequested` hiding the main window while leaving the Dock icon intact when `minimize_to_tray` is enabled.
- Intercept `Cmd+Q` (replacing the default Quit item in the macOS app menu), Dock Quit (`applicationShouldTerminate:` attached dynamically to the `NSApplication` delegate via `objc2::ffi::class_addMethod`), and `RunEvent::ExitRequested`: when `minimize_to_tray` is enabled and exit was not requested from the Menu Bar, hide the window and switch to `ActivationPolicy::Accessory` to remove the app from the Dock while keeping background notifications alive.
- Restore `ActivationPolicy::Regular`, re-apply the transparent Dock icon, activate the app, and show the window only when the user chooses an open action (`Abrir teteloso`, `Ver notificações`, Dock `Reopen`, or clicking a native notification); only `Sair do teteloso` (or `minimize_to_tray = false`) terminates the process.
- Generate full-size transparent mascot icons via `infra/brand/build-app-icons.mjs` and call `NSApplication.setApplicationIconImage` on `RunEvent::Ready` (and on return to `Regular`) in release builds so the running Dock icon remains transparent at full mascot scale.

## Consequences
- Users can clear **teteloso** from the Dock via `Cmd+Q` while keeping background reminders active, and explicitly quit from the Menu Bar whenever needed.
- The running Dock icon matches the transparent, full-size mascot design in both debug and release builds.

## Risks / Trade-offs
- Dynamically attaching `applicationShouldTerminate:` via `objc2::ffi::class_addMethod` relies on `tao`'s `NSApplicationDelegate` not implementing that selector; if a future Tauri/`tao` or AppKit update adds a built-in implementation or changes delegate ownership, `class_addMethod` will silently no-op and this hook must be migrated to Tauri's native lifecycle API.
- Returning `NSTerminateCancel` from `applicationShouldTerminate:` without checking macOS logout/restart AppleEvents can block system shutdown unless the user quits from the Menu Bar (known follow-up debt if unattended restarts become an issue).
- Runtime `NSApplication.setApplicationIconImage` only applies while the process is running; Finder and unlaunched Dock tiles remain subject to macOS system `.icns` framing.
