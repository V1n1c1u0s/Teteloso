use chrono::Local;
use tauri::State;

use crate::{
    application::use_cases::{
        CreateTask, GetDashboard, MarkAllNotificationsRead, UpdateTaskProgress,
    },
    infrastructure::persistence::repositories::{
        SqliteNotificationRepository, SqliteSystemHealthProvider, SqliteTaskRepository,
    },
    interfaces::{
        dto::{task_to_dto, CreateTaskRequestDto, DashboardDto, TaskDto},
        state::AppState,
    },
};

#[tauri::command]
pub fn get_dashboard(state: State<'_, AppState>) -> Result<DashboardDto, String> {
    let connection = state.connection.clone();
    GetDashboard::new(
        SqliteTaskRepository::new(connection.clone()),
        SqliteNotificationRepository::new(connection.clone()),
        SqliteSystemHealthProvider::new(connection),
    )
    .execute()
    .map(DashboardDto::from)
    .map_err(|error| error.to_string())
}

#[tauri::command]
pub fn create_task(
    state: State<'_, AppState>,
    request: CreateTaskRequestDto,
) -> Result<TaskDto, String> {
    let task = CreateTask::new(SqliteTaskRepository::new(state.connection.clone()))
        .execute(request.into())
        .map_err(|error| error.to_string())?;
    Ok(task_to_dto(task, Local::now().naive_local()))
}

#[tauri::command]
pub fn update_task_progress(
    state: State<'_, AppState>,
    task_id: String,
    progress: u8,
) -> Result<TaskDto, String> {
    let task = UpdateTaskProgress::new(SqliteTaskRepository::new(state.connection.clone()))
        .execute(&task_id, progress)
        .map_err(|error| error.to_string())?;
    Ok(task_to_dto(task, Local::now().naive_local()))
}

#[tauri::command]
pub fn mark_all_notifications_read(state: State<'_, AppState>) -> Result<(), String> {
    MarkAllNotificationsRead::new(SqliteNotificationRepository::new(state.connection.clone()))
        .execute()
        .map_err(|error| error.to_string())
}
