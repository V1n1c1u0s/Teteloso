use tauri::State;

use crate::{
    application::use_cases::{
        CreateCalendarEvent, CreateTask, DeleteCalendarEvent, DeleteNotification, DeleteTask,
        GetDashboard, MarkAllNotificationsRead, MarkNotificationRead, UpdateCalendarEvent,
        UpdateTask, UpdateTaskProgress,
    },
    infrastructure::persistence::repositories::{
        SqliteCalendarEventRepository, SqliteNotificationRepository, SqliteSystemHealthProvider,
        SqliteTaskRepository,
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
pub fn create_calendar_event(
    state: State<'_, AppState>,
    request: CalendarEventRequestDto,
) -> Result<CalendarEventDto, String> {
    CreateCalendarEvent::new(SqliteCalendarEventRepository::new(state.connection.clone()))
        .execute(request.into())
        .map(CalendarEventDto::from)
        .map_err(|error| error.to_string())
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
pub fn create_task(
    state: State<'_, AppState>,
    request: CreateTaskRequestDto,
) -> Result<TaskDto, String> {
    let now = state.now();
    let task = CreateTask::new(SqliteTaskRepository::new(state.connection.clone()))
        .execute_at(request.into(), now)
        .map_err(|error| error.to_string())?;
    Ok(task_to_dto(task, now))
}

#[tauri::command]
pub fn update_task_progress(
    state: State<'_, AppState>,
    task_id: String,
    progress: u8,
) -> Result<TaskDto, String> {
    let now = state.now();
    let task = UpdateTaskProgress::new(SqliteTaskRepository::new(state.connection.clone()))
        .execute_at(&task_id, progress, now)
        .map_err(|error| error.to_string())?;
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
