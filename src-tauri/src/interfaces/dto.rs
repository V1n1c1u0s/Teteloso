use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::{
    application::{
        ports::ApplicationError,
        use_cases::{
            DashboardSnapshot, EventRangeFilter, NotificationListFilter, NotificationPage,
            PerformancePoint, ReportsSummary, TaskListFilter, TaskPage,
        },
    },
    domain::{
        calendar_event::CalendarEvent,
        notification::Severity,
        task::{Task, TaskPriority, TaskStatus},
        time::{
            add_days, format_local_dmy_hm, format_local_hm, local_date_from_utc, now_utc,
            parse_timestamp_utc,
        },
        value_objects::DomainError,
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatusDto {
    NotStarted,
    InProgress,
    Completed,
    Overdue,
}

impl From<TaskStatus> for TaskStatusDto {
    fn from(status: TaskStatus) -> Self {
        match status {
            TaskStatus::NotStarted => Self::NotStarted,
            TaskStatus::InProgress => Self::InProgress,
            TaskStatus::Completed => Self::Completed,
            TaskStatus::Overdue => Self::Overdue,
        }
    }
}

impl From<TaskStatusDto> for TaskStatus {
    fn from(status: TaskStatusDto) -> Self {
        match status {
            TaskStatusDto::NotStarted => Self::NotStarted,
            TaskStatusDto::InProgress => Self::InProgress,
            TaskStatusDto::Completed => Self::Completed,
            TaskStatusDto::Overdue => Self::Overdue,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskPriorityDto {
    High,
    #[default]
    Medium,
    Low,
}

impl From<TaskPriority> for TaskPriorityDto {
    fn from(priority: TaskPriority) -> Self {
        match priority {
            TaskPriority::High => Self::High,
            TaskPriority::Medium => Self::Medium,
            TaskPriority::Low => Self::Low,
        }
    }
}

impl From<TaskPriorityDto> for TaskPriority {
    fn from(priority: TaskPriorityDto) -> Self {
        match priority {
            TaskPriorityDto::High => Self::High,
            TaskPriorityDto::Medium => Self::Medium,
            TaskPriorityDto::Low => Self::Low,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SeverityDto {
    Success,
    Info,
    Warning,
    Error,
}

impl From<Severity> for SeverityDto {
    fn from(severity: Severity) -> Self {
        match severity {
            Severity::Success => Self::Success,
            Severity::Info => Self::Info,
            Severity::Warning => Self::Warning,
            Severity::Error => Self::Error,
        }
    }
}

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
                message: "Informe um título para a tarefa com até 120 caracteres.".into(),
            },
            DomainError::InvalidTaskCategory => Self {
                code: "INVALID_TASK_CATEGORY",
                message: "Informe uma categoria para a tarefa com até 60 caracteres.".into(),
            },
            DomainError::InvalidTaskDescription => Self {
                code: "INVALID_TASK_DESCRIPTION",
                message: "A descrição da tarefa deve ter no máximo 1000 caracteres.".into(),
            },
            DomainError::InvalidDueDate => Self {
                code: "INVALID_DUE_DATE",
                message: "A data e o horário do prazo são inválidos.".into(),
            },
            DomainError::InvalidTaskTags => Self {
                code: "INVALID_TASK_TAGS",
                message: "Use até 10 tags únicas com no máximo 40 caracteres cada.".into(),
            },
            DomainError::InvalidEventTitle => Self {
                code: "INVALID_EVENT_TITLE",
                message: "Informe um título para o evento com até 120 caracteres.".into(),
            },
            DomainError::InvalidEventCategory => Self {
                code: "INVALID_EVENT_CATEGORY",
                message: "Informe uma categoria para o evento com até 60 caracteres.".into(),
            },
            DomainError::InvalidEventDescription => Self {
                code: "INVALID_EVENT_DESCRIPTION",
                message: "A descrição do evento deve ter no máximo 1000 caracteres.".into(),
            },
            DomainError::InvalidEventSchedule => Self {
                code: "INVALID_EVENT_SCHEDULE",
                message: "O intervalo de data/horário ou o lembrete do evento é inválido.".into(),
            },
            DomainError::InvalidBackupPassphrase => Self {
                code: "INVALID_BACKUP_PASSPHRASE",
                message: "A frase-chave de recuperação deve ter pelo menos 12 caracteres (máx. 128), sem espaços nas pontas, com ao menos 6 caracteres diferentes e 2 tipos (letras, números ou símbolos) ou 4 palavras.".into(),
            },
            DomainError::BackupRateLimited { retry_after_seconds } => Self {
                code: "BACKUP_RATE_LIMITED",
                message: format!(
                    "Aguarde {retry_after_seconds}s antes de criar outro backup criptografado."
                ),
            },
        }
    }

    pub fn notification_rate_limited() -> Self {
        Self {
            code: "NOTIFICATION_RATE_LIMITED",
            message: "Aguarde alguns segundos antes de enviar outra notificação de teste.".into(),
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
    pub status: TaskStatusDto,
    pub due_label: String,
    pub due_at: String,
    pub priority: TaskPriorityDto,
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
    pub priority: TaskPriorityDto,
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
            priority: request.priority.into(),
            tags: request.tags,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskListQueryDto {
    pub status: Option<TaskStatusDto>,
    pub category: Option<String>,
    pub search: Option<String>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

impl From<TaskListQueryDto> for TaskListFilter {
    fn from(query: TaskListQueryDto) -> Self {
        Self {
            status: query.status.map(Into::into),
            category: query.category,
            search: query.search,
            limit: query.limit,
            offset: query.offset,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskPageDto {
    pub items: Vec<TaskDto>,
    pub total: usize,
}

impl TaskPageDto {
    pub fn from_page_at(page: TaskPage, now: Timestamp) -> Self {
        Self {
            items: page
                .items
                .into_iter()
                .map(|task| task_to_dto(task, now))
                .collect(),
            total: page.total,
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
    pub severity: SeverityDto,
    pub is_read: bool,
    pub created_at: String,
}

impl From<crate::domain::notification::Notification> for NotificationDto {
    fn from(notification: crate::domain::notification::Notification) -> Self {
        Self {
            id: notification.id,
            title: notification.title,
            message: notification.message,
            category: notification.category,
            severity: notification.severity.into(),
            is_read: notification.is_read,
            created_at: notification.created_at,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationListQueryDto {
    #[serde(default)]
    pub unread_only: bool,
    pub category: Option<String>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

impl From<NotificationListQueryDto> for NotificationListFilter {
    fn from(query: NotificationListQueryDto) -> Self {
        Self {
            unread_only: query.unread_only,
            category: query.category,
            limit: query.limit,
            offset: query.offset,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NotificationPageDto {
    pub items: Vec<NotificationDto>,
    pub total: usize,
    pub unread_count: usize,
}

impl From<NotificationPage> for NotificationPageDto {
    fn from(page: NotificationPage) -> Self {
        Self {
            items: page.items.into_iter().map(NotificationDto::from).collect(),
            total: page.total,
            unread_count: page.unread_count,
        }
    }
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

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarRangeQueryDto {
    pub from: Option<String>,
    pub to: Option<String>,
}

impl From<CalendarRangeQueryDto> for EventRangeFilter {
    fn from(query: CalendarRangeQueryDto) -> Self {
        Self {
            from: query.from,
            to: query.to,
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
pub struct PerformancePointDto {
    pub date: String,
    pub completed: usize,
    pub in_progress: usize,
    pub overdue: usize,
}

impl From<PerformancePoint> for PerformancePointDto {
    fn from(point: PerformancePoint) -> Self {
        Self {
            date: point.date,
            completed: point.completed,
            in_progress: point.in_progress,
            overdue: point.overdue,
        }
    }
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
    pub fn from_record_at(record: crate::application::ports::BackupRecord, now: Timestamp) -> Self {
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
pub struct ReportsSummaryDto {
    pub total_tasks: usize,
    pub completed_tasks: usize,
    pub in_progress_tasks: usize,
    pub overdue_tasks: usize,
    pub completion_rate: f64,
    pub categories: Vec<CategoryMetricDto>,
    pub history: Vec<PerformancePointDto>,
    pub recent_notifications: Vec<NotificationDto>,
}

const CATEGORY_COLORS: [&str; 5] = ["#1488ef", "#0878d2", "#05cbd1", "#9adf65", "#f6bd4c"];

impl From<ReportsSummary> for ReportsSummaryDto {
    fn from(summary: ReportsSummary) -> Self {
        Self {
            total_tasks: summary.total_tasks,
            completed_tasks: summary.completed_tasks,
            in_progress_tasks: summary.in_progress_tasks,
            overdue_tasks: summary.overdue_tasks,
            completion_rate: summary.completion_rate,
            categories: summary
                .categories
                .into_iter()
                .enumerate()
                .map(|(index, category)| CategoryMetricDto {
                    name: category.name,
                    count: category.count,
                    color: CATEGORY_COLORS[index % CATEGORY_COLORS.len()].into(),
                })
                .collect(),
            history: summary
                .history
                .into_iter()
                .map(PerformancePointDto::from)
                .collect(),
            recent_notifications: summary
                .recent_notifications
                .into_iter()
                .map(NotificationDto::from)
                .collect(),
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
    pub history: Vec<PerformancePointDto>,
    pub system_health: SystemHealthDto,
}

impl DashboardDto {
    pub fn from_snapshot_at(snapshot: DashboardSnapshot, now: Timestamp) -> Self {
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
                    color: CATEGORY_COLORS[index % CATEGORY_COLORS.len()].into(),
                })
                .collect(),
            notifications: snapshot
                .notifications
                .into_iter()
                .map(NotificationDto::from)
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
            history: snapshot
                .history
                .into_iter()
                .map(PerformancePointDto::from)
                .collect(),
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
        Self::from_snapshot_at(snapshot, now_utc())
    }
}

pub fn task_to_dto(task: Task, now: Timestamp) -> TaskDto {
    let status = task.effective_status_at(now);
    let due_at = task.due_at.unwrap_or_default();
    TaskDto {
        id: task.id,
        title: task.title,
        category: task.category,
        description: task.description,
        progress: task.progress.value(),
        status: status.into(),
        due_label: format_due_label(&due_at, status, now),
        due_at,
        priority: task.priority.into(),
        tags: task.tags,
    }
}

fn format_due_label(value: &str, status: TaskStatus, now: Timestamp) -> String {
    if status == TaskStatus::Completed {
        return "Concluída".into();
    }
    let Some(due_at) = parse_timestamp_utc(value) else {
        return "Sem prazo".into();
    };
    if status == TaskStatus::Overdue || due_at < now {
        return "Atrasada".into();
    }
    let due_date = local_date_from_utc(due_at);
    let today = local_date_from_utc(now);
    let tomorrow = local_date_from_utc(add_days(now, 1));
    if due_date == today {
        return format!("Hoje {}", format_local_hm(due_at));
    }
    if due_date == tomorrow {
        return format!("Amanhã {}", format_local_hm(due_at));
    }
    format_local_dmy_hm(due_at)
}

fn format_timestamp(value: &str, now: Timestamp) -> String {
    let Some(timestamp) = parse_timestamp_utc(value) else {
        return value.to_owned();
    };
    let ts_date = local_date_from_utc(timestamp);
    let today = local_date_from_utc(now);
    let yesterday = local_date_from_utc(add_days(now, -1));
    if ts_date == today {
        return format!("Hoje {}", format_local_hm(timestamp));
    }
    if ts_date == yesterday {
        return format!("Ontem {}", format_local_hm(timestamp));
    }
    format_local_dmy_hm(timestamp)
}

#[cfg(test)]
mod tests {
    use super::{format_due_label, format_timestamp};
    use crate::domain::{task::TaskStatus, time::parse_timestamp_utc};

    #[test]
    fn formats_due_dates_for_the_dashboard_in_portuguese() {
        let now = parse_timestamp_utc("2026-12-14T10:00:00").unwrap();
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
                severity: super::SeverityDto::Success,
                is_read: false,
                created_at: "2026-12-14T10:00:00Z".into(),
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
            "2026-12-14T10:00:00Z"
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
    fn maps_domain_validation_event_and_permission_errors_to_stable_codes() {
        let title_err = super::CommandErrorDto::from_application_error(
            crate::application::ports::ApplicationError::Validation(
                crate::domain::value_objects::DomainError::InvalidTaskTitle,
            ),
        );
        assert_eq!(title_err.code, "INVALID_TASK_TITLE");

        let event_err = super::CommandErrorDto::from_application_error(
            crate::application::ports::ApplicationError::Validation(
                crate::domain::value_objects::DomainError::InvalidEventTitle,
            ),
        );
        assert_eq!(event_err.code, "INVALID_EVENT_TITLE");
        assert!(event_err.message.contains("evento"));

        let permission_err = super::CommandErrorDto::from_application_error(
            crate::application::ports::ApplicationError::NotificationPermissionDenied,
        );
        assert_eq!(permission_err.code, "NOTIFICATION_PERMISSION_DENIED");
        assert!(permission_err.message.contains("Notificações"));
    }
}
