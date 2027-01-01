use tauri::{AppHandle, Emitter, Runtime, State};
use tauri_plugin_opener::OpenerExt;
use zeroize::Zeroizing;

use crate::{
    application::{
        ports::{
            ApplicationError, NativeNotificationDispatcher, NotificationRepository,
            PreferenceRepository,
        },
        use_cases::{
            CreateCalendarEvent, CreateEncryptedBackup, CreateTask, DeleteCalendarEvent,
            DeleteNotification, DeleteTask, EvaluateDueNotifications, GetDashboard,
            GetReportsSummary, ListBackups, ListCalendarEvents, ListNotifications, ListTasks,
            MarkAllNotificationsRead, MarkNotificationRead, UpdateCalendarEvent, UpdateTask,
            UpdateTaskProgress, BACKUP_COOLDOWN_SECONDS,
        },
    },
    domain::{
        notification::{Notification, Severity},
        time::format_utc_rfc3339,
        value_objects::DomainError,
    },
    infrastructure::notifications::native_notifier::TauriNativeNotificationDispatcher,
    interfaces::{
        dto::{
            task_to_dto, BackupRecordDto, CalendarEventDto, CalendarEventRequestDto,
            CalendarRangeQueryDto, CommandErrorDto, CreateTaskRequestDto, DashboardDto,
            NotificationListQueryDto, NotificationPageDto, ReportsSummaryDto, TaskDto,
            TaskListQueryDto, TaskPageDto,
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

async fn run_db<T, F>(work: F) -> Result<T, CommandErrorDto>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, CommandErrorDto> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|error| {
            eprintln!("blocking database task failed: {error}");
            CommandErrorDto::internal_error()
        })?
}

#[tauri::command]
pub async fn open_external_url<R: Runtime>(
    app: AppHandle<R>,
    url: String,
) -> Result<(), CommandErrorDto> {
    if !is_allowed_external_url(&url) {
        return Err(CommandErrorDto::forbidden_external_url());
    }
    run_db(move || {
        app.opener().open_url(&url, None::<&str>).map_err(|error| {
            eprintln!("failed to open external URL: {error}");
            CommandErrorDto::external_open_failed()
        })
    })
    .await
}

#[tauri::command]
pub async fn create_encrypted_backup(
    state: State<'_, AppState>,
    passphrase: String,
) -> Result<BackupRecordDto, CommandErrorDto> {
    let secret = Zeroizing::new(passphrase);
    let cloned = state.inner().clone();
    let backup_guard = cloned.try_acquire_backup_slot().ok_or_else(|| {
        CommandErrorDto::from_application_error(ApplicationError::Validation(
            DomainError::BackupRateLimited {
                retry_after_seconds: BACKUP_COOLDOWN_SECONDS as u64,
            },
        ))
    })?;
    run_db(move || {
        let _guard = backup_guard;
        let now = cloned.now();
        CreateEncryptedBackup::new(cloned.backup_repository())
            .execute_at(secret.as_str(), now)
            .map(|record| BackupRecordDto::from_record_at(record, now))
            .map_err(CommandErrorDto::from_application_error)
    })
    .await
}

#[tauri::command]
pub async fn list_backups(
    state: State<'_, AppState>,
) -> Result<Vec<BackupRecordDto>, CommandErrorDto> {
    let cloned = state.inner().clone();
    run_db(move || {
        let now = cloned.now();
        ListBackups::new(cloned.backup_repository())
            .execute()
            .map(|records| {
                records
                    .into_iter()
                    .map(|record| BackupRecordDto::from_record_at(record, now))
                    .collect()
            })
            .map_err(CommandErrorDto::from_application_error)
    })
    .await
}

#[tauri::command]
pub async fn get_dashboard(state: State<'_, AppState>) -> Result<DashboardDto, CommandErrorDto> {
    let cloned = state.inner().clone();
    run_db(move || {
        let now = cloned.now();
        GetDashboard::new(
            cloned.task_repository(),
            cloned.notification_repository(),
            cloned.system_health_provider(),
            cloned.calendar_event_repository(),
        )
        .execute_at(now)
        .map(|snapshot| DashboardDto::from_snapshot_at(snapshot, now))
        .map_err(CommandErrorDto::from_application_error)
    })
    .await
}

#[tauri::command]
pub async fn list_tasks(
    state: State<'_, AppState>,
    query: Option<TaskListQueryDto>,
) -> Result<TaskPageDto, CommandErrorDto> {
    let cloned = state.inner().clone();
    let filter = query.unwrap_or_default().into();
    run_db(move || {
        let now = cloned.now();
        ListTasks::new(cloned.task_repository())
            .execute_at(filter, now)
            .map(|page| TaskPageDto::from_page_at(page, now))
            .map_err(CommandErrorDto::from_application_error)
    })
    .await
}

#[tauri::command]
pub async fn list_calendar_events(
    state: State<'_, AppState>,
    query: Option<CalendarRangeQueryDto>,
) -> Result<Vec<CalendarEventDto>, CommandErrorDto> {
    let cloned = state.inner().clone();
    let filter = query.unwrap_or_default().into();
    run_db(move || {
        ListCalendarEvents::new(cloned.calendar_event_repository())
            .execute(filter)
            .map(|events| events.into_iter().map(CalendarEventDto::from).collect())
            .map_err(CommandErrorDto::from_application_error)
    })
    .await
}

#[tauri::command]
pub async fn list_notifications(
    state: State<'_, AppState>,
    query: Option<NotificationListQueryDto>,
) -> Result<NotificationPageDto, CommandErrorDto> {
    let cloned = state.inner().clone();
    let filter = query.unwrap_or_default().into();
    run_db(move || {
        ListNotifications::new(cloned.notification_repository())
            .execute(filter)
            .map(NotificationPageDto::from)
            .map_err(CommandErrorDto::from_application_error)
    })
    .await
}

#[tauri::command]
pub async fn get_reports_summary(
    state: State<'_, AppState>,
    days: Option<usize>,
) -> Result<ReportsSummaryDto, CommandErrorDto> {
    let cloned = state.inner().clone();
    let window_days = days.unwrap_or(30);
    run_db(move || {
        let now = cloned.now();
        GetReportsSummary::new(cloned.task_repository(), cloned.notification_repository())
            .execute_at(window_days, now)
            .map(ReportsSummaryDto::from)
            .map_err(CommandErrorDto::from_application_error)
    })
    .await
}

#[tauri::command]
pub async fn create_calendar_event<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    request: CalendarEventRequestDto,
) -> Result<CalendarEventDto, CommandErrorDto> {
    let cloned = state.inner().clone();
    let event = run_db(move || {
        let now = cloned.now();
        let notifications = cloned.notification_repository();
        CreateCalendarEvent::new(cloned.calendar_event_repository())
            .execute_with_notification(request.into(), &notifications, now)
            .map(CalendarEventDto::from)
            .map_err(CommandErrorDto::from_application_error)
    })
    .await?;
    let _ = app.emit("notifications-updated", ());
    spawn_due_notification_check(app, state.inner().clone());
    Ok(event)
}

#[tauri::command]
pub async fn update_calendar_event<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    event_id: String,
    request: CalendarEventRequestDto,
) -> Result<CalendarEventDto, CommandErrorDto> {
    let cloned = state.inner().clone();
    let event = run_db(move || {
        UpdateCalendarEvent::new(cloned.calendar_event_repository())
            .execute(event_id, request.into())
            .map(CalendarEventDto::from)
            .map_err(CommandErrorDto::from_application_error)
    })
    .await?;
    spawn_due_notification_check(app, state.inner().clone());
    Ok(event)
}

#[tauri::command]
pub async fn delete_calendar_event(
    state: State<'_, AppState>,
    event_id: String,
) -> Result<(), CommandErrorDto> {
    let cloned = state.inner().clone();
    run_db(move || {
        DeleteCalendarEvent::new(cloned.calendar_event_repository())
            .execute(&event_id)
            .map_err(CommandErrorDto::from_application_error)
    })
    .await
}

#[tauri::command]
pub async fn create_task<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    request: CreateTaskRequestDto,
) -> Result<TaskDto, CommandErrorDto> {
    let cloned = state.inner().clone();
    let dto = run_db(move || {
        let now = cloned.now();
        CreateTask::new(cloned.task_repository())
            .execute_at(request.into(), now)
            .map(|task| task_to_dto(task, now))
            .map_err(CommandErrorDto::from_application_error)
    })
    .await?;
    let _ = app.emit("notifications-updated", ());
    spawn_due_notification_check(app, state.inner().clone());
    Ok(dto)
}

#[tauri::command]
pub async fn update_task_progress<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    task_id: String,
    progress: u8,
) -> Result<TaskDto, CommandErrorDto> {
    let cloned = state.inner().clone();
    let (dto, emitted, reminders_enabled) = run_db(move || {
        let now = cloned.now();
        let notifications = cloned.notification_repository();
        let (task, emitted) = UpdateTaskProgress::new(cloned.task_repository())
            .execute_at_with_notification(&task_id, progress, &notifications, now)
            .map_err(CommandErrorDto::from_application_error)?;
        let reminders_enabled = if emitted.is_some() {
            cloned
                .preference_repository()
                .get_reminders_enabled()
                .unwrap_or(true)
        } else {
            false
        };
        Ok((task_to_dto(task, now), emitted, reminders_enabled))
    })
    .await?;

    if let Some(notice) = emitted {
        let _ = app.emit("notifications-updated", ());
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
    Ok(dto)
}

#[tauri::command]
pub async fn update_task<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    task_id: String,
    request: CreateTaskRequestDto,
) -> Result<TaskDto, CommandErrorDto> {
    let cloned = state.inner().clone();
    let dto = run_db(move || {
        let now = cloned.now();
        UpdateTask::new(cloned.task_repository())
            .execute(&task_id, request.into(), now)
            .map(|task| task_to_dto(task, now))
            .map_err(CommandErrorDto::from_application_error)
    })
    .await?;
    spawn_due_notification_check(app, state.inner().clone());
    Ok(dto)
}

#[tauri::command]
pub async fn delete_task(
    state: State<'_, AppState>,
    task_id: String,
) -> Result<(), CommandErrorDto> {
    let cloned = state.inner().clone();
    run_db(move || {
        DeleteTask::new(cloned.task_repository())
            .execute(&task_id)
            .map_err(CommandErrorDto::from_application_error)
    })
    .await
}

#[tauri::command]
pub async fn mark_all_notifications_read(
    state: State<'_, AppState>,
) -> Result<(), CommandErrorDto> {
    let cloned = state.inner().clone();
    run_db(move || {
        MarkAllNotificationsRead::new(cloned.notification_repository())
            .execute()
            .map_err(CommandErrorDto::from_application_error)
    })
    .await
}

#[tauri::command]
pub async fn mark_notification_read(
    state: State<'_, AppState>,
    notification_id: String,
) -> Result<(), CommandErrorDto> {
    let cloned = state.inner().clone();
    run_db(move || {
        MarkNotificationRead::new(cloned.notification_repository())
            .execute(&notification_id)
            .map_err(CommandErrorDto::from_application_error)
    })
    .await
}

#[tauri::command]
pub async fn delete_notification(
    state: State<'_, AppState>,
    notification_id: String,
) -> Result<(), CommandErrorDto> {
    let cloned = state.inner().clone();
    run_db(move || {
        DeleteNotification::new(cloned.notification_repository())
            .execute(&notification_id)
            .map_err(CommandErrorDto::from_application_error)
    })
    .await
}

#[tauri::command]
pub async fn get_reminders_enabled(state: State<'_, AppState>) -> Result<bool, CommandErrorDto> {
    let cloned = state.inner().clone();
    run_db(move || {
        cloned
            .preference_repository()
            .get_reminders_enabled()
            .map_err(CommandErrorDto::from_application_error)
    })
    .await
}

#[tauri::command]
pub async fn set_reminders_enabled(
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<(), CommandErrorDto> {
    let cloned = state.inner().clone();
    run_db(move || {
        cloned
            .preference_repository()
            .set_reminders_enabled(enabled)
            .map_err(CommandErrorDto::from_application_error)
    })
    .await
}

#[tauri::command]
pub async fn get_minimize_to_tray(state: State<'_, AppState>) -> Result<bool, CommandErrorDto> {
    let cloned = state.inner().clone();
    run_db(move || {
        cloned
            .preference_repository()
            .get_minimize_to_tray()
            .map_err(CommandErrorDto::from_application_error)
    })
    .await
}

#[tauri::command]
pub async fn set_minimize_to_tray(
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<(), CommandErrorDto> {
    let cloned = state.inner().clone();
    run_db(move || {
        cloned
            .preference_repository()
            .set_minimize_to_tray(enabled)
            .map_err(CommandErrorDto::from_application_error)
    })
    .await
}

#[tauri::command]
pub async fn send_test_notification<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
) -> Result<(), CommandErrorDto> {
    if !state.try_acquire_test_notification_slot() {
        return Err(CommandErrorDto::notification_rate_limited());
    }
    let cloned = state.inner().clone();
    let (title, message) = run_db(move || {
        let now = cloned.now();
        let notification = Notification {
            id: uuid::Uuid::new_v4().to_string(),
            title: "Teteloso • Notificações ativas".into(),
            message: "Os alertas nativos do sistema estão prontos para avisar sobre prazos de tarefas, atrasos e lembretes da agenda.".into(),
            category: "Sistema".into(),
            severity: Severity::Info,
            is_read: false,
            created_at: format_utc_rfc3339(now),
        };
        cloned
            .notification_repository()
            .insert_notification(&notification)
            .map_err(CommandErrorDto::from_application_error)?;
        Ok((notification.title, notification.message))
    })
    .await?;
    let _ = app.emit("notifications-updated", ());
    run_db(move || {
        TauriNativeNotificationDispatcher::new(app)
            .send(&title, &message)
            .map_err(CommandErrorDto::from_application_error)
    })
    .await
}

#[tauri::command]
pub async fn sync_due_notifications<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
) -> Result<usize, CommandErrorDto> {
    let cloned_state = state.inner().clone();
    run_db(move || {
        evaluate_and_dispatch_due_notifications(&app, &cloned_state)
            .map_err(CommandErrorDto::from_application_error)
    })
    .await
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
    let emitted = EvaluateDueNotifications::new(
        state.task_repository(),
        state.calendar_event_repository(),
        state.notification_repository(),
    )
    .execute_at(state.now())?;

    if !emitted.is_empty() {
        let _ = app.emit("notifications-updated", ());
        let reminders_enabled = state
            .preference_repository()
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
    use crate::{
        application::use_cases::GetDashboard,
        infrastructure::persistence::encrypted_sqlite::EncryptedDatabase,
        interfaces::state::AppState,
    };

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

    #[test]
    fn executes_concurrent_database_reads_without_deadlock_or_poisoning() {
        let dir = tempfile::tempdir().unwrap();
        let db = EncryptedDatabase::open(":memory:", "concurrency-test-key").unwrap();
        let state = AppState::new(db.into_shared_connection(), dir.path().join("backups"));
        state.prime_health_cache();

        let handles: Vec<_> = (0..8)
            .map(|_| {
                let cloned = state.clone();
                std::thread::spawn(move || {
                    let snapshot = GetDashboard::new(
                        cloned.task_repository(),
                        cloned.notification_repository(),
                        cloned.system_health_provider(),
                        cloned.calendar_event_repository(),
                    )
                    .execute_at(cloned.now())
                    .unwrap();
                    assert_eq!(snapshot.system_health.database_status, "available");
                })
            })
            .collect();

        for handle in handles {
            handle.join().unwrap();
        }
    }
}
