use tauri::{AppHandle, Emitter, Runtime, State};
use tauri_plugin_opener::OpenerExt;
use zeroize::Zeroizing;

use crate::{
    application::{
        ports::{NativeNotificationDispatcher, NotificationRepository, PreferenceRepository},
        use_cases::{
            CreateCalendarEvent, CreateEncryptedBackup, CreateTask, DeleteCalendarEvent,
            DeleteNotification, DeleteTask, EvaluateDueNotifications, GetDashboard, ListBackups,
            MarkAllNotificationsRead, MarkNotificationRead, UpdateCalendarEvent, UpdateTask,
            UpdateTaskProgress,
        },
    },
    domain::notification::{Notification, Severity},
    infrastructure::{
        notifications::native_notifier::TauriNativeNotificationDispatcher,
        persistence::repositories::{
            SqliteBackupRepository, SqliteCalendarEventRepository, SqliteNotificationRepository,
            SqlitePreferenceRepository, SqliteSystemHealthProvider, SqliteTaskRepository,
        },
    },
    interfaces::{
        dto::{
            task_to_dto, BackupRecordDto, CalendarEventDto, CalendarEventRequestDto,
            CommandErrorDto, CreateTaskRequestDto, DashboardDto, TaskDto,
        },
        state::AppState,
    },
};

const ALLOWED_EXTERNAL_URLS: &[&str] = &[
    "https://github.com/V1n1c1u0s/Teteloso",
    "https://github.com/V1n1c1u0s/Teteloso#readme",
];

pub(crate) fn is_allowed_external_url(url: &str) -> bool {
    ALLOWED_EXTERNAL_URLS.contains(&url)
}

#[tauri::command]
pub fn open_external_url<R: Runtime>(
    app: AppHandle<R>,
    url: String,
) -> Result<(), CommandErrorDto> {
    if !is_allowed_external_url(&url) {
        return Err(CommandErrorDto::forbidden_external_url());
    }
    app.opener().open_url(&url, None::<&str>).map_err(|error| {
        eprintln!("failed to open external URL: {error}");
        CommandErrorDto::external_open_failed()
    })
}

#[tauri::command]
pub fn create_encrypted_backup(
    state: State<'_, AppState>,
    passphrase: String,
) -> Result<BackupRecordDto, CommandErrorDto> {
    let secret = Zeroizing::new(passphrase);
    let now = state.now();
    let repo = SqliteBackupRepository::new(state.connection.clone(), state.backups_dir().clone());
    CreateEncryptedBackup::new(repo)
        .execute_at(secret.as_str(), now)
        .map(|record| BackupRecordDto::from_record_at(record, now))
        .map_err(CommandErrorDto::from_application_error)
}

#[tauri::command]
pub fn list_backups(state: State<'_, AppState>) -> Result<Vec<BackupRecordDto>, CommandErrorDto> {
    let now = state.now();
    let repo = SqliteBackupRepository::new(state.connection.clone(), state.backups_dir().clone());
    ListBackups::new(repo)
        .execute()
        .map(|records| {
            records
                .into_iter()
                .map(|record| BackupRecordDto::from_record_at(record, now))
                .collect()
        })
        .map_err(CommandErrorDto::from_application_error)
}

#[tauri::command]
pub fn get_dashboard(state: State<'_, AppState>) -> Result<DashboardDto, CommandErrorDto> {
    let now = state.now();
    let connection = state.connection.clone();
    GetDashboard::new(
        SqliteTaskRepository::new(connection.clone()),
        SqliteNotificationRepository::new(connection.clone()),
        SqliteSystemHealthProvider::new(connection),
        SqliteCalendarEventRepository::new(state.connection.clone()),
    )
    .execute_at(now)
    .map(|snapshot| DashboardDto::from_snapshot_at(snapshot, now))
    .map_err(CommandErrorDto::from_application_error)
}

#[tauri::command]
pub fn create_calendar_event<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    request: CalendarEventRequestDto,
) -> Result<CalendarEventDto, CommandErrorDto> {
    let now = state.now();
    let notifications = SqliteNotificationRepository::new(state.connection.clone());
    let event =
        CreateCalendarEvent::new(SqliteCalendarEventRepository::new(state.connection.clone()))
            .execute_with_notification(request.into(), &notifications, now)
            .map(CalendarEventDto::from)
            .map_err(CommandErrorDto::from_application_error)?;
    let _ = app.emit("notifications-updated", ());
    spawn_due_notification_check(app, state.inner().clone());
    Ok(event)
}

#[tauri::command]
pub fn update_calendar_event<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    event_id: String,
    request: CalendarEventRequestDto,
) -> Result<CalendarEventDto, CommandErrorDto> {
    let event =
        UpdateCalendarEvent::new(SqliteCalendarEventRepository::new(state.connection.clone()))
            .execute(event_id, request.into())
            .map(CalendarEventDto::from)
            .map_err(CommandErrorDto::from_application_error)?;
    spawn_due_notification_check(app, state.inner().clone());
    Ok(event)
}

#[tauri::command]
pub fn delete_calendar_event(
    state: State<'_, AppState>,
    event_id: String,
) -> Result<(), CommandErrorDto> {
    DeleteCalendarEvent::new(SqliteCalendarEventRepository::new(state.connection.clone()))
        .execute(&event_id)
        .map_err(CommandErrorDto::from_application_error)
}

#[tauri::command]
pub fn create_task<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    request: CreateTaskRequestDto,
) -> Result<TaskDto, CommandErrorDto> {
    let now = state.now();
    let task = CreateTask::new(SqliteTaskRepository::new(state.connection.clone()))
        .execute_at(request.into(), now)
        .map_err(CommandErrorDto::from_application_error)?;
    let _ = app.emit("notifications-updated", ());
    spawn_due_notification_check(app, state.inner().clone());
    Ok(task_to_dto(task, now))
}

#[tauri::command]
pub fn update_task_progress<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    task_id: String,
    progress: u8,
) -> Result<TaskDto, CommandErrorDto> {
    let now = state.now();
    let notifications = SqliteNotificationRepository::new(state.connection.clone());
    let (task, emitted) =
        UpdateTaskProgress::new(SqliteTaskRepository::new(state.connection.clone()))
            .execute_at_with_notification(&task_id, progress, &notifications, now)
            .map_err(CommandErrorDto::from_application_error)?;
    if let Some(notice) = emitted {
        let _ = app.emit("notifications-updated", ());
        let reminders_enabled = SqlitePreferenceRepository::new(state.connection.clone())
            .get_reminders_enabled()
            .unwrap_or(true);
        if reminders_enabled {
            let app_handle = app.clone();
            let title = notice.title.clone();
            let message = notice.message.clone();
            tauri::async_runtime::spawn_blocking(move || {
                if let Err(error) =
                    TauriNativeNotificationDispatcher::new(app_handle).send(&title, &message)
                {
                    eprintln!("native notification dispatch failed: {error}");
                }
            });
        }
    }
    Ok(task_to_dto(task, now))
}

#[tauri::command]
pub fn update_task<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    task_id: String,
    request: CreateTaskRequestDto,
) -> Result<TaskDto, CommandErrorDto> {
    let now = state.now();
    let task = UpdateTask::new(SqliteTaskRepository::new(state.connection.clone()))
        .execute(&task_id, request.into(), now)
        .map_err(CommandErrorDto::from_application_error)?;
    spawn_due_notification_check(app, state.inner().clone());
    Ok(task_to_dto(task, now))
}

#[tauri::command]
pub fn delete_task(state: State<'_, AppState>, task_id: String) -> Result<(), CommandErrorDto> {
    DeleteTask::new(SqliteTaskRepository::new(state.connection.clone()))
        .execute(&task_id)
        .map_err(CommandErrorDto::from_application_error)
}

#[tauri::command]
pub fn mark_all_notifications_read(state: State<'_, AppState>) -> Result<(), CommandErrorDto> {
    MarkAllNotificationsRead::new(SqliteNotificationRepository::new(state.connection.clone()))
        .execute()
        .map_err(CommandErrorDto::from_application_error)
}

#[tauri::command]
pub fn mark_notification_read(
    state: State<'_, AppState>,
    notification_id: String,
) -> Result<(), CommandErrorDto> {
    MarkNotificationRead::new(SqliteNotificationRepository::new(state.connection.clone()))
        .execute(&notification_id)
        .map_err(CommandErrorDto::from_application_error)
}

#[tauri::command]
pub fn delete_notification(
    state: State<'_, AppState>,
    notification_id: String,
) -> Result<(), CommandErrorDto> {
    DeleteNotification::new(SqliteNotificationRepository::new(state.connection.clone()))
        .execute(&notification_id)
        .map_err(CommandErrorDto::from_application_error)
}

#[tauri::command]
pub fn get_reminders_enabled(state: State<'_, AppState>) -> Result<bool, CommandErrorDto> {
    SqlitePreferenceRepository::new(state.connection.clone())
        .get_reminders_enabled()
        .map_err(CommandErrorDto::from_application_error)
}

#[tauri::command]
pub fn set_reminders_enabled(
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<(), CommandErrorDto> {
    SqlitePreferenceRepository::new(state.connection.clone())
        .set_reminders_enabled(enabled)
        .map_err(CommandErrorDto::from_application_error)
}

#[tauri::command]
pub fn get_minimize_to_tray(state: State<'_, AppState>) -> Result<bool, CommandErrorDto> {
    SqlitePreferenceRepository::new(state.connection.clone())
        .get_minimize_to_tray()
        .map_err(CommandErrorDto::from_application_error)
}

#[tauri::command]
pub fn set_minimize_to_tray(
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<(), CommandErrorDto> {
    SqlitePreferenceRepository::new(state.connection.clone())
        .set_minimize_to_tray(enabled)
        .map_err(CommandErrorDto::from_application_error)
}

#[tauri::command]
pub async fn send_test_notification<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
) -> Result<(), CommandErrorDto> {
    let now = state.now();
    let notification = Notification {
        id: uuid::Uuid::new_v4().to_string(),
        title: "Teteloso • Notificações ativas".into(),
        message: "Os alertas nativos do sistema estão prontos para avisar sobre prazos de tarefas, atrasos e lembretes da agenda.".into(),
        category: "Sistema".into(),
        severity: Severity::Info,
        is_read: false,
        created_at: now.format("%Y-%m-%dT%H:%M:%S").to_string(),
    };
    SqliteNotificationRepository::new(state.connection.clone())
        .insert_notification(&notification)
        .map_err(CommandErrorDto::from_application_error)?;
    let _ = app.emit("notifications-updated", ());
    let title = notification.title.clone();
    let message = notification.message.clone();
    tauri::async_runtime::spawn_blocking(move || {
        TauriNativeNotificationDispatcher::new(app)
            .send(&title, &message)
            .map_err(CommandErrorDto::from_application_error)
    })
    .await
    .map_err(|error| {
        eprintln!("send_test_notification task panicked: {error}");
        CommandErrorDto::internal_error()
    })?
}

#[tauri::command]
pub async fn sync_due_notifications<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
) -> Result<usize, CommandErrorDto> {
    let cloned_state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        evaluate_and_dispatch_due_notifications(&app, &cloned_state)
            .map_err(CommandErrorDto::from_application_error)
    })
    .await
    .map_err(|error| {
        eprintln!("sync_due_notifications task panicked: {error}");
        CommandErrorDto::internal_error()
    })?
}

fn spawn_due_notification_check<R: Runtime>(app: AppHandle<R>, state: AppState) {
    tauri::async_runtime::spawn_blocking(move || {
        if let Err(error) = evaluate_and_dispatch_due_notifications(&app, &state) {
            eprintln!("due notification check failed: {error}");
        }
    });
}

pub fn evaluate_and_dispatch_due_notifications<R: Runtime>(
    app: &AppHandle<R>,
    state: &AppState,
) -> Result<usize, crate::application::ports::ApplicationError> {
    let connection = state.connection.clone();
    let emitted = EvaluateDueNotifications::new(
        SqliteTaskRepository::new(connection.clone()),
        SqliteCalendarEventRepository::new(connection.clone()),
        SqliteNotificationRepository::new(connection.clone()),
    )
    .execute_at(state.now())?;

    if !emitted.is_empty() {
        let _ = app.emit("notifications-updated", ());
        let reminders_enabled = SqlitePreferenceRepository::new(connection)
            .get_reminders_enabled()
            .unwrap_or(true);
        if reminders_enabled {
            let dispatcher = TauriNativeNotificationDispatcher::new(app.clone());
            for notice in &emitted {
                if let Err(error) = dispatcher.send(&notice.title, &notice.message) {
                    eprintln!("native notification dispatch failed: {error}");
                }
            }
        }
    }
    Ok(emitted.len())
}

#[cfg(test)]
mod tests {
    use super::is_allowed_external_url;

    #[test]
    fn allows_only_exact_allowlisted_external_urls() {
        assert!(is_allowed_external_url(
            "https://github.com/V1n1c1u0s/Teteloso"
        ));
        assert!(is_allowed_external_url(
            "https://github.com/V1n1c1u0s/Teteloso#readme"
        ));

        for blocked in [
            "https://evil.example",
            "https://github.com/V1n1c1u0s/Teteloso/issues",
            "https://github.com/V1n1c1u0s/Teteloso.evil.com",
            "http://github.com/V1n1c1u0s/Teteloso",
            "javascript:alert(1)",
            "file:///etc/passwd",
        ] {
            assert!(!is_allowed_external_url(blocked), "should block {blocked}");
        }
    }
}
