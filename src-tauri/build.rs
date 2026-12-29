const APP_COMMANDS: &[&str] = &[
    "get_dashboard",
    "list_tasks",
    "list_calendar_events",
    "list_notifications",
    "get_reports_summary",
    "create_calendar_event",
    "update_calendar_event",
    "delete_calendar_event",
    "create_task",
    "update_task",
    "delete_task",
    "update_task_progress",
    "mark_all_notifications_read",
    "mark_notification_read",
    "delete_notification",
    "get_reminders_enabled",
    "set_reminders_enabled",
    "get_minimize_to_tray",
    "set_minimize_to_tray",
    "send_test_notification",
    "sync_due_notifications",
    "open_external_url",
    "create_encrypted_backup",
    "list_backups",
];

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(APP_COMMANDS)),
    )
    .expect("failed to build Tauri application manifest");
}
