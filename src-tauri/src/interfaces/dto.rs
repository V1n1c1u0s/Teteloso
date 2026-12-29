use chrono::{Duration, Local, NaiveDateTime};
use serde::{Deserialize, Serialize};

use crate::{
    application::{
        ports::ApplicationError,
        use_cases::{DashboardSnapshot, PerformancePoint},
    },
    domain::{
        calendar_event::CalendarEvent,
        notification::Severity,
        task::{Task, TaskPriority, TaskStatus},
        value_objects::DomainError,
    },
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandErrorDto {
    pub code: &'static str,
    pub message: String,
}

impl CommandErrorDto {
    pub fn from_application_error(error: ApplicationError) -> Self {
        match error {
            ApplicationError::Validation(domain_error) => Self::from_domain_error(domain_error),
            ApplicationError::NotFound => Self {
                code: "NOT_FOUND",
                message: "O item solicitado não foi encontrado.".into(),
            },
            ApplicationError::NotificationPermissionDenied => Self {
                code: "NOTIFICATION_PERMISSION_DENIED",
                message: "Notificações desativadas no sistema operacional. Ative o teteloso nas configurações de notificações do SO.".into(),
            },
            ApplicationError::NotificationDelivery(detail) => {
                eprintln!("native notification delivery failed: {detail}");
                Self {
                    code: "NOTIFICATION_DELIVERY_FAILED",
                    message: "Não foi possível entregar o alerta nativo do sistema.".into(),
                }
            }
            ApplicationError::InvalidData(detail) => {
                eprintln!("invalid stored data encountered: {detail}");
                Self {
                    code: "INVALID_DATA",
                    message: "Os dados locais encontrados são inválidos.".into(),
                }
            }
            ApplicationError::Repository(detail) => {
                eprintln!("repository error: {detail}");
                Self {
                    code: "PERSISTENCE_ERROR",
                    message: "Não foi possível concluir a operação no banco de dados local.".into(),
                }
            }
        }
    }

    pub fn from_domain_error(error: DomainError) -> Self {
        match error {
            DomainError::InvalidProgress(_) => Self {
                code: "INVALID_PROGRESS",
                message: "O progresso deve estar entre 0% e 100%.".into(),
            },
            DomainError::InvalidTaskTitle => Self {
                code: "INVALID_TASK_TITLE",
                message: "Informe um título com até 120 caracteres.".into(),
            },
            DomainError::InvalidTaskCategory => Self {
                code: "INVALID_TASK_CATEGORY",
                message: "Informe uma categoria com até 60 caracteres.".into(),
            },
            DomainError::InvalidTaskDescription => Self {
                code: "INVALID_TASK_DESCRIPTION",
                message: "A descrição deve ter no máximo 1000 caracteres.".into(),
            },
            DomainError::InvalidDueDate => Self {
                code: "INVALID_DUE_DATE",
                message: "A data e o horário do prazo são inválidos.".into(),
            },
            DomainError::InvalidTaskTags => Self {
                code: "INVALID_TASK_TAGS",
                message: "Use até 10 tags únicas com no máximo 40 caracteres cada.".into(),
            },
            DomainError::InvalidEventSchedule => Self {
                code: "INVALID_EVENT_SCHEDULE",
                message: "O intervalo de data/horário ou o lembrete do evento é inválido.".into(),
            },
            DomainError::InvalidBackupPassphrase => Self {
                code: "INVALID_BACKUP_PASSPHRASE",
                message: "A frase-chave de recuperação deve ter pelo menos 12 caracteres.".into(),
            },
        }
    }

    pub fn forbidden_external_url() -> Self {
        Self {
            code: "FORBIDDEN_EXTERNAL_URL",
            message: "Este endereço externo não é permitido.".into(),
        }
    }

    pub fn external_open_failed() -> Self {
        Self {
            code: "EXTERNAL_OPEN_FAILED",
            message: "Não foi possível abrir o link no navegador padrão.".into(),
        }
    }

    pub fn internal_error() -> Self {
        Self {
            code: "INTERNAL_ERROR",
            message: "Ocorreu um erro interno ao processar a solicitação.".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskDto {
    pub id: String,
    pub title: String,
    pub category: String,
    pub description: Option<String>,
    pub progress: u8,
    pub status: TaskStatus,
    pub due_label: String,
    pub due_at: String,
    pub priority: TaskPriority,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTaskRequestDto {
    pub title: String,
    pub description: Option<String>,
    pub category: String,
    pub due_at: Option<String>,
    #[serde(default)]
    pub priority: TaskPriority,
    #[serde(default)]
    pub tags: Vec<String>,
}

impl From<CreateTaskRequestDto> for crate::application::use_cases::CreateTaskInput {
    fn from(request: CreateTaskRequestDto) -> Self {
        Self {
            title: request.title,
            description: request.description,
            category: request.category,
            due_at: request.due_at,
            priority: request.priority,
            tags: request.tags,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationDto {
    pub id: String,
    pub title: String,
    pub message: String,
    pub category: String,
    pub severity: Severity,
    pub is_read: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarEventDto {
    pub id: String,
    pub title: String,
    pub category: String,
    pub description: Option<String>,
    pub starts_at: String,
    pub ends_at: String,
    pub reminder_minutes: Option<u16>,
}

impl From<CalendarEvent> for CalendarEventDto {
    fn from(event: CalendarEvent) -> Self {
        Self {
            id: event.id,
            title: event.title,
            category: event.category,
            description: event.description,
            starts_at: event.starts_at,
            ends_at: event.ends_at,
            reminder_minutes: event.reminder_minutes,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarEventRequestDto {
    pub title: String,
    pub category: String,
    pub description: Option<String>,
    pub starts_at: String,
    pub ends_at: String,
    pub reminder_minutes: Option<u16>,
}

impl From<CalendarEventRequestDto> for crate::application::use_cases::CalendarEventInput {
    fn from(request: CalendarEventRequestDto) -> Self {
        Self {
            title: request.title,
            category: request.category,
            description: request.description,
            starts_at: request.starts_at,
            ends_at: request.ends_at,
            reminder_minutes: request.reminder_minutes,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryMetricDto {
    pub name: String,
    pub count: usize,
    pub color: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemHealthDto {
    pub database_status: String,
    pub last_backup: Option<String>,
    pub app_version: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupRecordDto {
    pub id: String,
    pub completed_at: String,
    pub status: String,
    pub file_name: String,
}

impl BackupRecordDto {
    pub fn from_record_at(
        record: crate::application::ports::BackupRecord,
        now: NaiveDateTime,
    ) -> Self {
        Self {
            id: record.id,
            completed_at: format_timestamp(&record.completed_at, now),
            status: record.status,
            file_name: record.file_name,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardDto {
    pub total_tasks: usize,
    pub completed_tasks: usize,
    pub in_progress_tasks: usize,
    pub overdue_tasks: usize,
    pub completion_rate: f64,
    pub weekly_change: f64,
    pub weekly_comparison_available: bool,
    pub historical_data_available: bool,
    pub tasks: Vec<TaskDto>,
    pub categories: Vec<CategoryMetricDto>,
    pub notifications: Vec<NotificationDto>,
    pub upcoming_tasks: Vec<TaskDto>,
    pub events: Vec<CalendarEventDto>,
    pub history: Vec<PerformancePoint>,
    pub system_health: SystemHealthDto,
}

impl DashboardDto {
    pub fn from_snapshot_at(snapshot: DashboardSnapshot, now: NaiveDateTime) -> Self {
        const COLORS: [&str; 5] = ["#1488ef", "#0878d2", "#05cbd1", "#9adf65", "#f6bd4c"];
        Self {
            total_tasks: snapshot.total_tasks,
            completed_tasks: snapshot.completed_tasks,
            in_progress_tasks: snapshot.in_progress_tasks,
            overdue_tasks: snapshot.overdue_tasks,
            completion_rate: snapshot.completion_rate,
            weekly_change: snapshot.weekly_change,
            weekly_comparison_available: snapshot.weekly_comparison_available,
            historical_data_available: snapshot.historical_data_available,
            tasks: snapshot
                .tasks
                .into_iter()
                .map(|task| task_to_dto(task, now))
                .collect(),
            categories: snapshot
                .categories
                .into_iter()
                .enumerate()
                .map(|(index, category)| CategoryMetricDto {
                    name: category.name,
                    count: category.count,
                    color: COLORS[index % COLORS.len()].into(),
                })
                .collect(),
            notifications: snapshot
                .notifications
                .into_iter()
                .map(|notification| NotificationDto {
                    id: notification.id,
                    title: notification.title,
                    message: notification.message,
                    category: notification.category,
                    severity: notification.severity,
                    is_read: notification.is_read,
                    created_at: notification.created_at,
                })
                .collect(),
            upcoming_tasks: snapshot
                .upcoming_tasks
                .into_iter()
                .map(|task| task_to_dto(task, now))
                .collect(),
            events: snapshot
                .events
                .into_iter()
                .map(CalendarEventDto::from)
                .collect(),
            history: snapshot.history,
            system_health: SystemHealthDto {
                database_status: snapshot.system_health.database_status,
                last_backup: snapshot
                    .system_health
                    .last_backup
                    .map(|value| format_timestamp(&value, now)),
                app_version: snapshot.system_health.app_version,
            },
        }
    }
}

impl From<DashboardSnapshot> for DashboardDto {
    fn from(snapshot: DashboardSnapshot) -> Self {
        Self::from_snapshot_at(snapshot, Local::now().naive_local())
    }
}

pub fn task_to_dto(task: Task, now: NaiveDateTime) -> TaskDto {
    let due_at = task.due_at.unwrap_or_default();
    TaskDto {
        id: task.id,
        title: task.title,
        category: task.category,
        description: task.description,
        progress: task.progress.value(),
        status: task.status,
        due_label: format_due_label(&due_at, task.status, now),
        due_at,
        priority: task.priority,
        tags: task.tags,
    }
}

fn format_due_label(value: &str, status: TaskStatus, now: NaiveDateTime) -> String {
    if status == TaskStatus::Completed {
        return "Concluída".into();
    }
    let Some(due_at) = parse_datetime(value) else {
        return "Sem prazo".into();
    };
    if status == TaskStatus::Overdue || due_at < now {
        return "Atrasada".into();
    }
    if due_at.date() == now.date() {
        return format!("Hoje {}", due_at.format("%H:%M"));
    }
    if due_at.date() == (now + Duration::days(1)).date() {
        return format!("Amanhã {}", due_at.format("%H:%M"));
    }
    due_at.format("%d/%m/%Y %H:%M").to_string()
}

fn format_timestamp(value: &str, now: NaiveDateTime) -> String {
    let Some(timestamp) = parse_datetime(value) else {
        return value.to_owned();
    };
    if timestamp.date() == now.date() {
        return format!("Hoje {}", timestamp.format("%H:%M"));
    }
    if timestamp.date() == (now - Duration::days(1)).date() {
        return format!("Ontem {}", timestamp.format("%H:%M"));
    }
    timestamp.format("%d/%m/%Y %H:%M").to_string()
}

fn parse_datetime(value: &str) -> Option<NaiveDateTime> {
    [
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%dT%H:%M",
        "%Y-%m-%d %H:%M",
    ]
    .iter()
    .find_map(|format| NaiveDateTime::parse_from_str(value, format).ok())
}

#[cfg(test)]
mod tests {
    use super::{format_due_label, format_timestamp};
    use crate::domain::task::TaskStatus;
    use chrono::NaiveDate;

    #[test]
    fn formats_due_dates_for_the_dashboard_in_portuguese() {
        let now = NaiveDate::from_ymd_opt(2026, 12, 14)
            .unwrap()
            .and_hms_opt(10, 0, 0)
            .unwrap();
        assert_eq!(
            format_due_label("2026-12-14T14:30:00", TaskStatus::InProgress, now),
            "Hoje 14:30"
        );
        assert_eq!(
            format_due_label("2026-12-15T09:00:00", TaskStatus::NotStarted, now),
            "Amanhã 09:00"
        );
        assert_eq!(
            format_due_label("2026-12-13T09:00:00", TaskStatus::Overdue, now),
            "Atrasada"
        );
        assert_eq!(
            format_due_label("", TaskStatus::NotStarted, now),
            "Sem prazo"
        );
        assert_eq!(
            format_due_label("", TaskStatus::Completed, now),
            "Concluída"
        );
        assert_eq!(format_timestamp("2026-12-13 09:00:00", now), "Ontem 09:00");
    }

    #[test]
    fn dashboard_contract_serializes_using_frontend_camel_case_fields() {
        let payload = serde_json::to_value(super::DashboardDto {
            total_tasks: 0,
            completed_tasks: 0,
            in_progress_tasks: 0,
            overdue_tasks: 0,
            completion_rate: 0.0,
            weekly_change: 0.0,
            weekly_comparison_available: false,
            historical_data_available: false,
            tasks: Vec::new(),
            categories: Vec::new(),
            notifications: vec![super::NotificationDto {
                id: "notice-1".into(),
                title: "Backup".into(),
                message: "Concluído".into(),
                category: "Sistema".into(),
                severity: crate::domain::notification::Severity::Success,
                is_read: false,
                created_at: "2026-12-14 10:00:00".into(),
            }],
            upcoming_tasks: Vec::new(),
            events: Vec::new(),
            history: Vec::new(),
            system_health: super::SystemHealthDto {
                database_status: "available".into(),
                last_backup: None,
                app_version: "0.1.0".into(),
            },
        })
        .unwrap();

        assert_eq!(payload["totalTasks"], 0);
        assert_eq!(payload["historicalDataAvailable"], false);
        assert_eq!(payload["notifications"][0]["isRead"], false);
        assert_eq!(
            payload["notifications"][0]["createdAt"],
            "2026-12-14 10:00:00"
        );
        assert_eq!(payload["systemHealth"]["databaseStatus"], "available");
        assert!(payload.get("total_tasks").is_none());
    }

    #[test]
    fn task_creation_request_deserializes_camel_case_fields() {
        let request: super::CreateTaskRequestDto = serde_json::from_value(serde_json::json!({
            "title": "Review logs",
            "category": "Security",
            "description": "Inspect recent events",
            "dueAt": "2026-12-15T09:00"
        }))
        .unwrap();
        let input: crate::application::use_cases::CreateTaskInput = request.into();

        assert_eq!(input.title, "Review logs");
        assert_eq!(input.description.as_deref(), Some("Inspect recent events"));
        assert_eq!(input.category, "Security");
        assert_eq!(input.due_at.as_deref(), Some("2026-12-15T09:00"));
    }

    #[test]
    fn sanitizes_repository_errors_without_leaking_sql_or_paths() {
        let leaked = crate::application::ports::ApplicationError::Repository(
            "SQLITE_ERROR: no such column: tasks.secret_col in /Users/alice/Library/Application Support/teteloso.sqlite3".into(),
        );
        let dto = super::CommandErrorDto::from_application_error(leaked);

        assert_eq!(dto.code, "PERSISTENCE_ERROR");
        assert!(!dto.message.contains("SQLITE"));
        assert!(!dto.message.contains("tasks"));
        assert!(!dto.message.contains("/Users/"));
        assert!(!dto.message.contains("sqlite3"));
    }

    #[test]
    fn maps_domain_validation_and_permission_errors_to_stable_codes() {
        let title_err = super::CommandErrorDto::from_application_error(
            crate::application::ports::ApplicationError::Validation(
                crate::domain::value_objects::DomainError::InvalidTaskTitle,
            ),
        );
        assert_eq!(title_err.code, "INVALID_TASK_TITLE");

        let permission_err = super::CommandErrorDto::from_application_error(
            crate::application::ports::ApplicationError::NotificationPermissionDenied,
        );
        assert_eq!(permission_err.code, "NOTIFICATION_PERMISSION_DENIED");
        assert!(permission_err.message.contains("Notificações"));
    }
}
