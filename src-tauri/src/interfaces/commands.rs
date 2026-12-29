use tauri::{AppHandle, Emitter, Runtime, State};

use crate::{
    application::{
        ports::{NativeNotificationDispatcher, NotificationRepository, PreferenceRepository},
        use_cases::{
            CreateCalendarEvent, CreateTask, DeleteCalendarEvent, DeleteNotification, DeleteTask,
            EvaluateDueNotifications, GetDashboard, MarkAllNotificationsRead, MarkNotificationRead,
            UpdateCalendarEvent, UpdateTask, UpdateTaskProgress,
        },
    },
    domain::notification::{Notification, Severity},
    infrastructure::{
        notifications::native_notifier::TauriNativeNotificationDispatcher,
        persistence::repositories::{
            SqliteCalendarEventRepository, SqliteNotificationRepository,
            SqlitePreferenceRepository, SqliteSystemHealthProvider, SqliteTaskRepository,
        },
    },
    interfaces::{
        dto::{
            task_to_dto, CalendarEventDto, CalendarEventRequestDto, CreateTaskRequestDto,
            DashboardDto, TaskDto,
        },
        state::AppState,
    },
};

#[tauri::command]
pub fn get_dashboard(state: State<'_, AppState>) -> Result<DashboardDto, String> {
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
    .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn create_calendar_event<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    request: CalendarEventRequestDto,
) -> Result<CalendarEventDto, String> {
    let now = state.now();
    let notifications = SqliteNotificationRepository::new(state.connection.clone());
    let event =
        CreateCalendarEvent::new(SqliteCalendarEventRepository::new(state.connection.clone()))
            .execute_with_notification(request.into(), &notifications, now)
            .map(CalendarEventDto::from)
            .map_err(|error| error.to_string())?;
    let _ = app.emit("notifications-updated", ());
    Ok(event)
}

#[tauri::command]
pub fn update_calendar_event(
    state: State<'_, AppState>,
    event_id: String,
    request: CalendarEventRequestDto,
) -> Result<CalendarEventDto, String> {
    UpdateCalendarEvent::new(SqliteCalendarEventRepository::new(state.connection.clone()))
        .execute(event_id, request.into())
        .map(CalendarEventDto::from)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn delete_calendar_event(state: State<'_, AppState>, event_id: String) -> Result<(), String> {
    DeleteCalendarEvent::new(SqliteCalendarEventRepository::new(state.connection.clone()))
        .execute(&event_id)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn create_task<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    request: CreateTaskRequestDto,
) -> Result<TaskDto, String> {
    let now = state.now();
    let task = CreateTask::new(SqliteTaskRepository::new(state.connection.clone()))
        .execute_at(request.into(), now)
        .map_err(|error| error.to_string())?;
    let _ = app.emit("notifications-updated", ());
    Ok(task_to_dto(task, now))
}

#[tauri::command]
pub fn update_task_progress<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
    task_id: String,
    progress: u8,
) -> Result<TaskDto, String> {
    let now = state.now();
    let notifications = SqliteNotificationRepository::new(state.connection.clone());
    let (task, emitted) =
        UpdateTaskProgress::new(SqliteTaskRepository::new(state.connection.clone()))
            .execute_at_with_notification(&task_id, progress, &notifications, now)
            .map_err(|error| error.to_string())?;
    if let Some(notice) = emitted {
        let _ = app.emit("notifications-updated", ());
        let reminders_enabled = SqlitePreferenceRepository::new(state.connection.clone())
            .get_reminders_enabled()
            .unwrap_or(true);
        if reminders_enabled {
            let _ =
                TauriNativeNotificationDispatcher::new(app).send(&notice.title, &notice.message);
        }
    }
    Ok(task_to_dto(task, now))
}

#[tauri::command]
pub fn update_task(
    state: State<'_, AppState>,
    task_id: String,
    request: CreateTaskRequestDto,
) -> Result<TaskDto, String> {
    let now = state.now();
    let task = UpdateTask::new(SqliteTaskRepository::new(state.connection.clone()))
        .execute(&task_id, request.into(), now)
        .map_err(|error| error.to_string())?;
    Ok(task_to_dto(task, now))
}

#[tauri::command]
pub fn delete_task(state: State<'_, AppState>, task_id: String) -> Result<(), String> {
    DeleteTask::new(SqliteTaskRepository::new(state.connection.clone()))
        .execute(&task_id)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn mark_all_notifications_read(state: State<'_, AppState>) -> Result<(), String> {
    MarkAllNotificationsRead::new(SqliteNotificationRepository::new(state.connection.clone()))
        .execute()
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn mark_notification_read(
    state: State<'_, AppState>,
    notification_id: String,
) -> Result<(), String> {
    MarkNotificationRead::new(SqliteNotificationRepository::new(state.connection.clone()))
        .execute(&notification_id)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn delete_notification(
    state: State<'_, AppState>,
    notification_id: String,
) -> Result<(), String> {
    DeleteNotification::new(SqliteNotificationRepository::new(state.connection.clone()))
        .execute(&notification_id)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn get_reminders_enabled(state: State<'_, AppState>) -> Result<bool, String> {
    SqlitePreferenceRepository::new(state.connection.clone())
        .get_reminders_enabled()
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn set_reminders_enabled(state: State<'_, AppState>, enabled: bool) -> Result<(), String> {
    SqlitePreferenceRepository::new(state.connection.clone())
        .set_reminders_enabled(enabled)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn get_minimize_to_tray(state: State<'_, AppState>) -> Result<bool, String> {
    SqlitePreferenceRepository::new(state.connection.clone())
        .get_minimize_to_tray()
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn set_minimize_to_tray(state: State<'_, AppState>, enabled: bool) -> Result<(), String> {
    SqlitePreferenceRepository::new(state.connection.clone())
        .set_minimize_to_tray(enabled)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn send_test_notification<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
) -> Result<(), String> {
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
        .map_err(|error| error.to_string())?;
    let _ = app.emit("notifications-updated", ());
    TauriNativeNotificationDispatcher::new(app)
        .send(&notification.title, &notification.message)
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn sync_due_notifications<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AppState>,
) -> Result<usize, String> {
    evaluate_and_dispatch_due_notifications(&app, &state).map_err(|error| error.to_string())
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
