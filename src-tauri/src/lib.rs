pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod interfaces;

use std::{env, thread, time::Duration};
#[cfg(debug_assertions)]
use std::{
    fs,
    path::{Path, PathBuf},
};

use application::ports::PreferenceRepository;
use chrono::{Local, NaiveDateTime};
use infrastructure::{
    persistence::{encrypted_sqlite::EncryptedDatabase, repositories::SqlitePreferenceRepository},
    security::database_key::DatabaseKeyProvider,
};
use interfaces::state::AppState;
use tauri::{
    image::Image,
    menu::{MenuBuilder, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    Emitter, Manager, WindowEvent,
};
use zeroize::Zeroize;

#[cfg(not(debug_assertions))]
use infrastructure::security::database_key::OsDatabaseKeyProvider;
#[cfg(debug_assertions)]
use infrastructure::security::database_key::{
    DevDatabaseKeyProvider, TestProfileDatabaseKeyProvider,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir()?;
            let requested_profile = env::var("TETELOSO_TEST_PROFILE").ok();
            let seed_requested = env::var("TETELOSO_TEST_SEED").is_ok_and(|value| value == "1");
            let reset_requested = env::var("TETELOSO_TEST_RESET").is_ok_and(|value| value == "1");
            if (seed_requested || reset_requested) && requested_profile.is_none() {
                return Err(std::io::Error::other(
                    "test seed/reset requires TETELOSO_TEST_PROFILE",
                )
                .into());
            }

            #[cfg(not(debug_assertions))]
            if requested_profile.is_some() || seed_requested || reset_requested {
                return Err(
                    std::io::Error::other("test profiles are disabled in release builds").into(),
                );
            }

            #[cfg(debug_assertions)]
            let database_path = if let Some(profile) = requested_profile.as_deref() {
                test_profile_database_path(&app_data_dir, profile, reset_requested)?
            } else {
                debug_database_path(&app_data_dir)?
            };
            #[cfg(not(debug_assertions))]
            let database_path = app_data_dir.join("teteloso.sqlite3");

            #[cfg(debug_assertions)]
            let key_result = if let Some(profile) = requested_profile.as_deref() {
                let provider = TestProfileDatabaseKeyProvider::new(profile.to_owned());
                if database_path.exists() {
                    provider.get_existing_key()
                } else {
                    provider.get_or_create_key()
                }
            } else {
                let provider = DevDatabaseKeyProvider;
                if database_path.exists() {
                    provider.get_existing_key()
                } else {
                    provider.get_or_create_key()
                }
            };
            #[cfg(not(debug_assertions))]
            let key_result = {
                let provider = OsDatabaseKeyProvider;
                if database_path.exists() {
                    provider.get_existing_key()
                } else {
                    provider.get_or_create_key()
                }
            };
            let mut key = key_result.map_err(std::io::Error::other)?;
            let database_result = EncryptedDatabase::open(database_path, &key);
            key.zeroize();
            let database = database_result.map_err(std::io::Error::other)?;
            let shared_connection = database.into_shared_connection();
            let test_clock = requested_profile
                .as_ref()
                .map(|_| read_test_clock())
                .transpose()?;

            #[cfg(debug_assertions)]
            if seed_requested {
                let now = test_clock.unwrap_or_else(|| Local::now().naive_local());
                let mut connection = shared_connection
                    .lock()
                    .map_err(|_| std::io::Error::other("test database lock is unavailable"))?;
                infrastructure::persistence::simulation_seed::seed_simulation_data(
                    &mut connection,
                    now,
                )?;
            }

            let state = if let Some(now) = test_clock {
                AppState::with_test_clock(shared_connection, now)
            } else {
                AppState::new(shared_connection)
            };
            let scheduler_state = state.clone();
            let scheduler_app = app.handle().clone();
            let run_background_scheduler = requested_profile.is_none();
            app.manage(state);

            if run_background_scheduler {
                thread::spawn(move || {
                    thread::sleep(Duration::from_secs(2));
                    loop {
                        if let Err(error) =
                            interfaces::commands::evaluate_and_dispatch_due_notifications(
                                &scheduler_app,
                                &scheduler_state,
                            )
                        {
                            eprintln!("due notification scheduler check failed: {error}");
                        }
                        thread::sleep(Duration::from_secs(30));
                    }
                });
            }

            let click_app = app.handle().clone();
            infrastructure::notifications::native_notifier::init_macos_notifications(move || {
                show_main_window(&click_app);
                let _ = click_app.emit("navigate-route", "/notificacoes");
            });

            #[cfg(target_os = "macos")]
            {
                setup_macos_app_menu(app)?;
                let terminate_app = app.handle().clone();
                install_macos_terminate_guard(move || should_terminate_app(&terminate_app));
            }

            setup_tray(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let state = window.state::<AppState>();
                if !state.is_exit_requested() {
                    let minimize_to_tray =
                        SqlitePreferenceRepository::new(state.connection.clone())
                            .get_minimize_to_tray()
                            .unwrap_or(true);
                    if minimize_to_tray {
                        api.prevent_close();
                        let _ = window.hide();
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            interfaces::commands::get_dashboard,
            interfaces::commands::create_calendar_event,
            interfaces::commands::update_calendar_event,
            interfaces::commands::delete_calendar_event,
            interfaces::commands::create_task,
            interfaces::commands::update_task,
            interfaces::commands::delete_task,
            interfaces::commands::update_task_progress,
            interfaces::commands::mark_all_notifications_read,
            interfaces::commands::mark_notification_read,
            interfaces::commands::delete_notification,
            interfaces::commands::get_reminders_enabled,
            interfaces::commands::set_reminders_enabled,
            interfaces::commands::get_minimize_to_tray,
            interfaces::commands::set_minimize_to_tray,
            interfaces::commands::send_test_notification,
            interfaces::commands::sync_due_notifications
        ])
        .build(tauri::generate_context!());

    match result {
        Ok(app) => {
            app.run(|app_handle, event| {
                #[cfg(target_os = "macos")]
                match event {
                    tauri::RunEvent::Ready => {
                        apply_macos_dock_icon();
                    }
                    tauri::RunEvent::ExitRequested { api, .. }
                        if !should_terminate_app(app_handle) =>
                    {
                        api.prevent_exit();
                    }
                    tauri::RunEvent::Reopen {
                        has_visible_windows: false,
                        ..
                    } => {
                        show_main_window(app_handle);
                    }
                    _ => {}
                }
                #[cfg(not(target_os = "macos"))]
                let _ = (app_handle, event);
            });
        }
        Err(error) => {
            eprintln!("teteloso startup failed: {error}");
            std::process::exit(1);
        }
    }
}

#[cfg(target_os = "macos")]
static MACOS_SHOULD_TERMINATE: std::sync::OnceLock<Box<dyn Fn() -> bool + Send + Sync>> =
    std::sync::OnceLock::new();

#[cfg(target_os = "macos")]
fn should_terminate_app<R: tauri::Runtime>(app: &tauri::AppHandle<R>) -> bool {
    let state = app.state::<AppState>();
    if state.is_exit_requested() {
        return true;
    }
    let minimize_to_tray = SqlitePreferenceRepository::new(state.connection.clone())
        .get_minimize_to_tray()
        .unwrap_or(true);
    if minimize_to_tray {
        hide_from_dock(app);
        return false;
    }
    true
}

#[cfg(target_os = "macos")]
fn hide_from_dock<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {
    let app_handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(window) = app_handle.get_webview_window("main") {
            let _ = window.hide();
        }
        let _ = app_handle.set_activation_policy(tauri::ActivationPolicy::Accessory);
    });
}

#[cfg(target_os = "macos")]
fn setup_macos_app_menu<R: tauri::Runtime>(
    app: &mut tauri::App<R>,
) -> Result<(), Box<dyn std::error::Error>> {
    use tauri::menu::{Menu, MenuItemKind};

    let menu = Menu::default(app.handle())?;
    if let Some(MenuItemKind::Submenu(app_submenu)) = menu.items()?.into_iter().next() {
        let items = app_submenu.items()?;
        if !items.is_empty() {
            let _ = app_submenu.remove_at(items.len() - 1)?;
        }
        let hide_item = MenuItem::with_id(
            app,
            "app-cmd-q",
            "Ocultar do Dock",
            true,
            Some("CmdOrCtrl+Q"),
        )?;
        app_submenu.append(&hide_item)?;
    }
    app.set_menu(menu)?;
    app.on_menu_event(|app_handle, event| {
        if event.id().as_ref() == "app-cmd-q" && should_terminate_app(app_handle) {
            app_handle.state::<AppState>().request_exit();
            app_handle.exit(0);
        }
    });
    Ok(())
}

#[cfg(target_os = "macos")]
fn install_macos_terminate_guard<F: Fn() -> bool + Send + Sync + 'static>(should_terminate: F) {
    use objc2::{
        ffi::{class_addMethod, object_getClass},
        runtime::{AnyClass, AnyObject, Imp, Sel},
        sel, MainThreadMarker,
    };
    use objc2_app_kit::NSApplication;

    const NS_TERMINATE_CANCEL: usize = 0;
    const NS_TERMINATE_NOW: usize = 1;

    extern "C-unwind" fn application_should_terminate(
        _this: *mut AnyObject,
        _cmd: Sel,
        _sender: *mut AnyObject,
    ) -> usize {
        if let Some(callback) = MACOS_SHOULD_TERMINATE.get() {
            if !callback() {
                return NS_TERMINATE_CANCEL;
            }
        }
        NS_TERMINATE_NOW
    }

    let _ = MACOS_SHOULD_TERMINATE.set(Box::new(should_terminate));

    if let Some(mtm) = MainThreadMarker::new() {
        let app = NSApplication::sharedApplication(mtm);
        if let Some(delegate) = app.delegate() {
            let delegate_ptr = &*delegate as *const _ as *const AnyObject;
            // SAFETY: Executing on the macOS main thread (`MainThreadMarker::new()` succeeded).
            // `delegate_ptr` points to a live Objective-C delegate object; `application_should_terminate`
            // matches AppKit's `NSApplicationTerminateReply (*)(id, SEL, NSApplication*)` ABI (`Q@:@`).
            unsafe {
                let cls = object_getClass(delegate_ptr) as *mut AnyClass;
                if !cls.is_null() {
                    let imp: Imp = std::mem::transmute::<
                        extern "C-unwind" fn(*mut AnyObject, Sel, *mut AnyObject) -> usize,
                        Imp,
                    >(application_should_terminate);
                    let types = c"Q@:@".as_ptr();
                    let _ = class_addMethod(cls, sel!(applicationShouldTerminate:), imp, types);
                }
            }
        }
    }
}

#[cfg(target_os = "macos")]
fn apply_macos_dock_icon() {
    use objc2::{AllocAnyThread, MainThreadMarker};
    use objc2_app_kit::{NSApplication, NSImage};
    use objc2_foundation::NSData;

    if let Some(mtm) = MainThreadMarker::new() {
        let app = NSApplication::sharedApplication(mtm);
        let data = NSData::with_bytes(include_bytes!("../icons/icon.png"));
        if let Some(app_icon) = NSImage::initWithData(NSImage::alloc(), &data) {
            // SAFETY: Executing on the macOS main thread with a valid retained `NSImage`.
            unsafe { app.setApplicationIconImage(Some(&app_icon)) };
        }
    }
}

fn show_main_window<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {
    let app_handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        #[cfg(target_os = "macos")]
        {
            use objc2::MainThreadMarker;
            use objc2_app_kit::NSApplication;

            let _ = app_handle.set_activation_policy(tauri::ActivationPolicy::Regular);
            apply_macos_dock_icon();
            if let Some(mtm) = MainThreadMarker::new() {
                NSApplication::sharedApplication(mtm).activate();
            }
        }
        if let Some(window) = app_handle.get_webview_window("main") {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
        }
    });
}

fn setup_tray<R: tauri::Runtime>(
    app: &mut tauri::App<R>,
) -> Result<(), Box<dyn std::error::Error>> {
    let open_item = MenuItem::with_id(app, "open", "Abrir teteloso", true, None::<&str>)?;
    let notifications_item =
        MenuItem::with_id(app, "notifications", "Ver notificações", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, "quit", "Sair do teteloso", true, None::<&str>)?;
    let tray_menu = MenuBuilder::new(app)
        .items(&[&open_item, &notifications_item, &separator, &quit_item])
        .build()?;

    let tray_icon = Image::from_bytes(include_bytes!("../icons/tray-icon.png"))?;
    TrayIconBuilder::with_id("main-tray")
        .icon(tray_icon)
        .tooltip("teteloso")
        .menu(&tray_menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_main_window(app),
            "notifications" => {
                show_main_window(app);
                let _ = app.emit("navigate-route", "/notificacoes");
            }
            "quit" => {
                app.state::<AppState>().request_exit();
                app.exit(0);
            }
            _ => {}
        })
        .build(app)?;
    Ok(())
}

fn read_test_clock() -> Result<NaiveDateTime, std::io::Error> {
    let Some(value) = env::var("TETELOSO_TEST_CLOCK").ok() else {
        return Ok(Local::now().naive_local());
    };
    ["%Y-%m-%dT%H:%M:%S", "%Y-%m-%dT%H:%M", "%Y-%m-%d %H:%M:%S"]
        .iter()
        .find_map(|format| NaiveDateTime::parse_from_str(&value, format).ok())
        .ok_or_else(|| std::io::Error::other("TETELOSO_TEST_CLOCK must be an ISO local date-time"))
}

#[cfg(debug_assertions)]
fn debug_database_path(app_data_dir: &Path) -> Result<PathBuf, std::io::Error> {
    fs::create_dir_all(app_data_dir)?;
    let canonical_app_data = fs::canonicalize(app_data_dir)?;
    let production_database = canonical_app_data.join("teteloso.sqlite3");
    let dev_dir = canonical_app_data.join("dev");
    if dev_dir.exists() && fs::symlink_metadata(&dev_dir)?.file_type().is_symlink() {
        return Err(std::io::Error::other(
            "debug database directory cannot be a symlink",
        ));
    }
    fs::create_dir_all(&dev_dir)?;
    let canonical_dev = fs::canonicalize(&dev_dir)?;
    if !canonical_dev.starts_with(&canonical_app_data) || canonical_dev == canonical_app_data {
        return Err(std::io::Error::other(
            "debug database directory resolved outside its isolated path",
        ));
    }
    let database = canonical_dev.join("teteloso-dev.sqlite3");
    if database.exists() {
        let metadata = fs::symlink_metadata(&database)?;
        if metadata.file_type().is_symlink()
            || !fs::canonicalize(&database)?.starts_with(&canonical_dev)
        {
            return Err(std::io::Error::other(
                "debug database cannot be a symlink or resolve outside its isolated directory",
            ));
        }
    }
    if database == production_database {
        return Err(std::io::Error::other(
            "refusing to open the production database from a debug build",
        ));
    }
    Ok(database)
}

#[cfg(debug_assertions)]
fn test_profile_database_path(
    app_data_dir: &Path,
    profile: &str,
    reset: bool,
) -> Result<PathBuf, std::io::Error> {
    if profile.is_empty()
        || profile.len() > 40
        || profile.starts_with('-')
        || profile.ends_with('-')
        || !profile.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
        })
    {
        return Err(std::io::Error::other(
            "test profile name must be 1-40 lowercase letters, digits, or hyphens",
        ));
    }
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/teteloso-test-profiles");
    fs::create_dir_all(&base)?;
    let base = fs::canonicalize(base)?;
    let candidate = base.join(profile);
    if candidate.exists() && fs::symlink_metadata(&candidate)?.file_type().is_symlink() {
        return Err(std::io::Error::other("test profile cannot be a symlink"));
    }
    if reset && candidate.exists() {
        let canonical = fs::canonicalize(&candidate)?;
        if !canonical.starts_with(&base) || canonical == app_data_dir {
            return Err(std::io::Error::other(
                "refusing to reset a path outside the isolated test profile directory",
            ));
        }
        fs::remove_dir_all(canonical)?;
    }
    fs::create_dir_all(&candidate)?;
    let canonical = fs::canonicalize(candidate)?;
    if !canonical.starts_with(&base) || canonical == app_data_dir {
        return Err(std::io::Error::other(
            "test profile resolved outside its isolated directory",
        ));
    }
    let database = canonical.join("teteloso.sqlite3");
    if database.exists() {
        let metadata = fs::symlink_metadata(&database)?;
        if metadata.file_type().is_symlink()
            || !fs::canonicalize(&database)?.starts_with(&canonical)
        {
            return Err(std::io::Error::other(
                "test database cannot be a symlink or resolve outside its isolated profile",
            ));
        }
    }
    Ok(database)
}

#[cfg(all(test, debug_assertions))]
mod test_profile_tests {
    use super::{debug_database_path, test_profile_database_path, TestProfileDatabaseKeyProvider};
    use crate::infrastructure::persistence::encrypted_sqlite::EncryptedDatabase;
    use std::{env, fs, path::PathBuf};
    use zeroize::Zeroize;

    #[test]
    fn debug_default_database_path_is_isolated_from_production() {
        let app_data = tempfile::tempdir().unwrap();
        let production_db = fs::canonicalize(app_data.path())
            .unwrap()
            .join("teteloso.sqlite3");
        let dev_db = debug_database_path(app_data.path()).unwrap();

        assert_ne!(dev_db, production_db);
        assert_eq!(
            dev_db.file_name().and_then(|name| name.to_str()),
            Some("teteloso-dev.sqlite3")
        );
        assert!(dev_db.parent().unwrap().ends_with("dev"));
    }

    #[cfg(unix)]
    #[test]
    fn debug_database_path_rejects_symlinks_pointing_to_production() {
        let app_data = tempfile::tempdir().unwrap();
        let production_db = app_data.path().join("teteloso.sqlite3");
        fs::write(&production_db, b"production-placeholder").unwrap();
        let dev_dir = app_data.path().join("dev");
        fs::create_dir_all(&dev_dir).unwrap();
        std::os::unix::fs::symlink(&production_db, dev_dir.join("teteloso-dev.sqlite3")).unwrap();

        assert!(debug_database_path(app_data.path()).is_err());
    }

    #[test]
    fn profile_path_isolated_and_reset_scoped_to_named_test_profile() {
        let profile = format!("i-{}", uuid::Uuid::new_v4().simple());
        let app_data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("test-user-data");
        let database = test_profile_database_path(&app_data, &profile, false).unwrap();
        let profile_dir = database.parent().unwrap();
        assert!(profile_dir.starts_with(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/teteloso-test-profiles")
        ));
        assert_ne!(profile_dir, app_data);
        fs::write(&database, b"disposable-test-placeholder").unwrap();

        let reset_database = test_profile_database_path(&app_data, &profile, true).unwrap();

        assert_eq!(reset_database, database);
        assert!(!database.exists());
        fs::remove_dir_all(profile_dir).unwrap();
    }

    #[test]
    fn profile_names_reject_path_traversal_and_uppercase() {
        let app_data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("test-user-data");
        assert!(test_profile_database_path(&app_data, "../real-user", false).is_err());
        assert!(test_profile_database_path(&app_data, "UpperCase", false).is_err());
    }

    #[test]
    #[ignore = "requires an explicitly named disposable desktop test profile"]
    fn verifies_the_explicit_desktop_test_profile_database() {
        let profile = env::var("TETELOSO_VERIFY_PROFILE")
            .expect("set TETELOSO_VERIFY_PROFILE to the isolated profile name");
        let app_data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("consumer-app-data");
        let path = test_profile_database_path(&app_data, &profile, false).unwrap();
        assert!(
            path.is_file(),
            "the named test profile database does not exist"
        );
        let provider = TestProfileDatabaseKeyProvider::new(profile);
        let mut key = provider.get_existing_key().unwrap();
        let opened = EncryptedDatabase::open(&path, &key);
        key.zeroize();
        let database = opened.unwrap();
        let connection = database.connection();
        let version: i64 = connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        let counts: (i64, i64, i64, i64) = connection.query_row(
            "SELECT (SELECT count(*) FROM tasks), (SELECT count(*) FROM calendar_events), (SELECT count(*) FROM notifications), (SELECT count(*) FROM task_history)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        ).unwrap();
        assert_eq!(version, 4);
        assert!(
            counts.0 >= 42 && counts.1 >= 16 && counts.2 >= 8 && counts.3 >= 42,
            "test profile is missing seeded records: {counts:?}"
        );
        let integrity: String = connection
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))
            .unwrap();
        assert_eq!(integrity, "ok");
    }
}
