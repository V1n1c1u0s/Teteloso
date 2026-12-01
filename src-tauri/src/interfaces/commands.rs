use super::dto::SystemHealthDto;

#[tauri::command]
pub fn get_system_health() -> SystemHealthDto {
    SystemHealthDto {
        database_status: "unavailable".into(),
        last_backup: None,
        app_version: env!("CARGO_PKG_VERSION").into(),
    }
}
