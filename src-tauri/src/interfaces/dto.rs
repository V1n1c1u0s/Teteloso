use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemHealthDto {
    pub database_status: String,
    pub last_backup: Option<String>,
    pub app_version: String,
}
