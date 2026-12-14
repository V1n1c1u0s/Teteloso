use tauri::State;

use crate::{
    application::use_cases::{GetDashboard, MarkAllNotificationsRead},
    infrastructure::persistence::repositories::{
        SqliteNotificationRepository, SqliteSystemHealthProvider, SqliteTaskRepository,
    },
    interfaces::{dto::DashboardDto, state::AppState},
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
pub fn mark_all_notifications_read(state: State<'_, AppState>) -> Result<(), String> {
    MarkAllNotificationsRead::new(SqliteNotificationRepository::new(state.connection.clone()))
        .execute()
        .map_err(|error| error.to_string())
}
