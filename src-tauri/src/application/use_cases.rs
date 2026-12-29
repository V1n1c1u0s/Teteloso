use std::collections::BTreeMap;

use chrono::{Duration, Local, NaiveDate, NaiveDateTime};
use serde::Serialize;

use crate::domain::{
    notification::Notification,
    task::{Task, TaskPriority, TaskStatus},
};

use super::ports::{
    ApplicationError, BackupRecord, BackupRepository, CalendarEventRepository,
    NotificationRepository, SystemHealth, SystemHealthProvider, TaskCreationRepository,
    TaskRepository,
};
use crate::domain::{
    calendar_event::CalendarEvent,
    notification::Severity,
    value_objects::{DomainError, ProgressPercentage},
};

pub struct CreateEncryptedBackup<B> {
    backups: B,
}

impl<B: BackupRepository> CreateEncryptedBackup<B> {
    pub fn new(backups: B) -> Self {
        Self { backups }
    }

    pub fn execute_at(
        &self,
        passphrase: &str,
        now: NaiveDateTime,
    ) -> Result<BackupRecord, ApplicationError> {
        if passphrase.trim().chars().count() < 12 {
            return Err(ApplicationError::Validation(
                DomainError::InvalidBackupPassphrase,
            ));
        }
        let completed_at = now.format("%Y-%m-%d %H:%M:%S").to_string();
        self.backups
            .create_encrypted_backup(passphrase, &completed_at)
    }
}

pub struct ListBackups<B> {
    backups: B,
}

impl<B: BackupRepository> ListBackups<B> {
    pub fn new(backups: B) -> Self {
        Self { backups }
    }

    pub fn execute(&self) -> Result<Vec<BackupRecord>, ApplicationError> {
        self.backups.list_backups()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DashboardMetrics {
    pub total_tasks: usize,
    pub completed_tasks: usize,
    pub in_progress_tasks: usize,
    pub overdue_tasks: usize,
}

pub struct GetDashboardMetrics<R> {
    task_repository: R,
}

impl<R: TaskRepository> GetDashboardMetrics<R> {
    pub fn new(task_repository: R) -> Self {
        Self { task_repository }
    }

    pub fn execute(&self) -> Result<DashboardMetrics, ApplicationError> {
        let mut tasks = self.task_repository.list_tasks()?;
        let now = Local::now().naive_local();
        let recorded_at = now.format("%Y-%m-%d %H:%M:%S").to_string();
        for task in &mut tasks {
            let previous_status = task.status;
            task.update_progress_at(task.progress, now);
            if task.status != previous_status {
                self.task_repository.save_task_at(task, &recorded_at)?;
            }
        }
        let mut metrics = DashboardMetrics {
            total_tasks: tasks.len(),
            completed_tasks: 0,
            in_progress_tasks: 0,
            overdue_tasks: 0,
        };

        for task in tasks {
            match task.status {
                TaskStatus::Completed => metrics.completed_tasks += 1,
                TaskStatus::InProgress => metrics.in_progress_tasks += 1,
                TaskStatus::Overdue => metrics.overdue_tasks += 1,
                TaskStatus::NotStarted => {}
            }
        }

        Ok(metrics)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CategoryMetric {
    pub name: String,
    pub count: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DashboardSnapshot {
    pub total_tasks: usize,
    pub completed_tasks: usize,
    pub in_progress_tasks: usize,
    pub overdue_tasks: usize,
    pub completion_rate: f64,
    pub weekly_change: f64,
    pub weekly_comparison_available: bool,
    pub historical_data_available: bool,
    pub tasks: Vec<Task>,
    pub categories: Vec<CategoryMetric>,
    pub notifications: Vec<Notification>,
    pub upcoming_tasks: Vec<Task>,
    pub events: Vec<CalendarEvent>,
    pub history: Vec<PerformancePoint>,
    pub system_health: SystemHealth,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PerformancePoint {
    pub date: String,
    pub completed: usize,
    pub in_progress: usize,
    pub overdue: usize,
}

pub struct GetDashboard<T, N, H, E> {
    task_repository: T,
    notification_repository: N,
    system_health_provider: H,
    event_repository: E,
}

impl<T, N, H, E> GetDashboard<T, N, H, E>
where
    T: TaskRepository,
    N: NotificationRepository,
    H: SystemHealthProvider,
    E: CalendarEventRepository,
{
    pub fn new(
        task_repository: T,
        notification_repository: N,
        system_health_provider: H,
        event_repository: E,
    ) -> Self {
        Self {
            task_repository,
            notification_repository,
            system_health_provider,
            event_repository,
        }
    }

    pub fn execute(&self) -> Result<DashboardSnapshot, ApplicationError> {
        self.execute_at(chrono::Local::now().naive_local())
    }

    pub fn execute_at(&self, now: NaiveDateTime) -> Result<DashboardSnapshot, ApplicationError> {
        let mut tasks = self.task_repository.list_tasks()?;
        let recorded_at = now.format("%Y-%m-%d %H:%M:%S").to_string();
        for task in &mut tasks {
            let previous_status = task.status;
            task.update_progress_at(task.progress, now);
            if task.status != previous_status {
                self.task_repository.save_task_at(task, &recorded_at)?;
            }
        }
        let notifications = self.notification_repository.list_notifications()?;
        let system_health = self.system_health_provider.get_health()?;
        let events = self.event_repository.list_events()?;
        let history_entries = self.task_repository.list_history()?;
        let mut history_map = BTreeMap::<String, PerformancePoint>::new();
        for entry in history_entries {
            let date = entry.recorded_at.get(..10).unwrap_or_default().to_owned();
            let Ok(recorded_date) = NaiveDate::parse_from_str(&date, "%Y-%m-%d") else {
                continue;
            };
            if recorded_date < now.date() - Duration::days(13) || recorded_date > now.date() {
                continue;
            }
            let point = history_map.entry(date.clone()).or_insert(PerformancePoint {
                date,
                completed: 0,
                in_progress: 0,
                overdue: 0,
            });
            match entry.status.as_str() {
                "completed" => point.completed += 1,
                "in_progress" => point.in_progress += 1,
                "overdue" => point.overdue += 1,
                _ => {}
            }
        }
        let history = history_map.into_values().collect::<Vec<_>>();
        let current_week_completed = history
            .iter()
            .filter(|point| {
                NaiveDate::parse_from_str(&point.date, "%Y-%m-%d")
                    .is_ok_and(|date| date >= now.date() - Duration::days(6))
            })
            .map(|point| point.completed)
            .sum::<usize>();
        let prior_week_completed = history
            .iter()
            .filter(|point| {
                NaiveDate::parse_from_str(&point.date, "%Y-%m-%d")
                    .is_ok_and(|date| date < now.date() - Duration::days(6))
            })
            .map(|point| point.completed)
            .sum::<usize>();
        let weekly_change = if prior_week_completed == 0 {
            0.0
        } else {
            (current_week_completed as f64 - prior_week_completed as f64) * 100.0
                / prior_week_completed as f64
        };
        let total_tasks = tasks.len();
        let completed_tasks = tasks
            .iter()
            .filter(|task| task.status == TaskStatus::Completed)
            .count();
        let in_progress_tasks = tasks
            .iter()
            .filter(|task| task.status == TaskStatus::InProgress)
            .count();
        let overdue_tasks = tasks
            .iter()
            .filter(|task| task.status == TaskStatus::Overdue)
            .count();
        let completion_rate = if total_tasks == 0 {
            0.0
        } else {
            completed_tasks as f64 * 100.0 / total_tasks as f64
        };

        let mut counts = BTreeMap::new();
        for task in &tasks {
            *counts.entry(task.category.clone()).or_insert(0) += 1;
        }
        let categories = counts
            .into_iter()
            .map(|(name, count)| CategoryMetric { name, count })
            .collect();

        let mut upcoming_tasks: Vec<_> = tasks
            .iter()
            .filter(|task| {
                task.status != TaskStatus::Completed
                    && task
                        .due_at
                        .as_deref()
                        .and_then(parse_datetime)
                        .is_some_and(|due_at| due_at >= now)
            })
            .cloned()
            .collect();
        upcoming_tasks.sort_by(|left, right| left.due_at.cmp(&right.due_at));

        Ok(DashboardSnapshot {
            total_tasks,
            completed_tasks,
            in_progress_tasks,
            overdue_tasks,
            completion_rate,
            weekly_change,
            weekly_comparison_available: prior_week_completed > 0,
            historical_data_available: !history.is_empty(),
            tasks,
            categories,
            notifications,
            upcoming_tasks,
            events,
            history,
            system_health,
        })
    }
}

pub struct MarkAllNotificationsRead<R> {
    notification_repository: R,
}
pub struct MarkNotificationRead<R> {
    notification_repository: R,
}
pub struct DeleteNotification<R> {
    notification_repository: R,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateTaskInput {
    pub title: String,
    pub description: Option<String>,
    pub category: String,
    pub due_at: Option<String>,
    pub priority: TaskPriority,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarEventInput {
    pub title: String,
    pub category: String,
    pub description: Option<String>,
    pub starts_at: String,
    pub ends_at: String,
    pub reminder_minutes: Option<u16>,
}

pub struct CreateCalendarEvent<R> {
    repository: R,
}
pub struct UpdateCalendarEvent<R> {
    repository: R,
}
pub struct DeleteCalendarEvent<R> {
    repository: R,
}

impl<R: CalendarEventRepository> CreateCalendarEvent<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
    pub fn execute(&self, input: CalendarEventInput) -> Result<CalendarEvent, ApplicationError> {
        let event = CalendarEvent::create(
            uuid::Uuid::new_v4().to_string(),
            input.title,
            input.category,
            input.description,
            input.starts_at,
            input.ends_at,
            input.reminder_minutes,
        )?;
        self.repository.insert_event(&event)?;
        Ok(event)
    }

    pub fn execute_with_notification<N: NotificationRepository>(
        &self,
        input: CalendarEventInput,
        notifications: &N,
        now: NaiveDateTime,
    ) -> Result<CalendarEvent, ApplicationError> {
        let event = self.execute(input)?;
        let schedule_label = match (
            parse_datetime(&event.starts_at),
            parse_datetime(&event.ends_at),
        ) {
            (Some(starts), Some(ends)) => format!(
                "“{}” em {} das {} às {}.",
                event.title,
                starts.format("%d/%m/%Y"),
                starts.format("%H:%M"),
                ends.format("%H:%M")
            ),
            _ => format!(
                "“{}” ({} – {}).",
                event.title, event.starts_at, event.ends_at
            ),
        };
        let mut message = schedule_label;
        if let Some(minutes) = event.reminder_minutes {
            if minutes == 0 {
                message.push_str(" Lembrete no horário.");
            } else {
                message.push_str(&format!(
                    " Lembrete {} antes.",
                    format_duration_pt_br(i64::from(minutes))
                ));
            }
        }
        if let Some(excerpt) = clip_excerpt(event.description.as_deref(), 90) {
            message.push_str(&format!(" — {excerpt}"));
        }
        let notification = Notification {
            id: uuid::Uuid::new_v4().to_string(),
            title: format!("Evento agendado • {}", event.category),
            message,
            category: "Agenda".into(),
            severity: Severity::Info,
            is_read: false,
            created_at: now.format("%Y-%m-%dT%H:%M:%S").to_string(),
        };
        notifications.insert_notification(&notification)?;
        Ok(event)
    }
}

impl<R: CalendarEventRepository> UpdateCalendarEvent<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
    pub fn execute(
        &self,
        id: String,
        input: CalendarEventInput,
    ) -> Result<CalendarEvent, ApplicationError> {
        let event = CalendarEvent::create(
            id,
            input.title,
            input.category,
            input.description,
            input.starts_at,
            input.ends_at,
            input.reminder_minutes,
        )?;
        self.repository.save_event(&event)?;
        Ok(event)
    }
}

impl<R: CalendarEventRepository> DeleteCalendarEvent<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
    pub fn execute(&self, id: &str) -> Result<(), ApplicationError> {
        self.repository.delete_event(id)
    }
}

pub struct CreateTask<R> {
    repository: R,
}
pub struct UpdateTask<R> {
    repository: R,
}
pub struct DeleteTask<R> {
    repository: R,
}

impl<R: TaskCreationRepository> CreateTask<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub fn execute(&self, input: CreateTaskInput) -> Result<Task, ApplicationError> {
        self.execute_at(input, Local::now().naive_local())
    }

    pub fn execute_at(
        &self,
        input: CreateTaskInput,
        now: NaiveDateTime,
    ) -> Result<Task, ApplicationError> {
        let task = Task::create(
            uuid::Uuid::new_v4().to_string(),
            input.title,
            input.description,
            input.category,
            input.due_at,
            now,
        )?
        .with_metadata(input.priority, input.tags)?;
        let due_label = task
            .due_at
            .as_deref()
            .and_then(parse_datetime)
            .map(|due| due.format("%d/%m às %H:%M").to_string())
            .unwrap_or_else(|| "Sem prazo".into());
        let mut message = format!(
            "“{}” • Prioridade {} • Prazo: {}.",
            task.title,
            priority_label(task.priority),
            due_label
        );
        if let Some(excerpt) = clip_excerpt(task.description.as_deref(), 90) {
            message.push_str(&format!(" — {excerpt}"));
        }
        let notification = Notification {
            id: uuid::Uuid::new_v4().to_string(),
            title: format!("Nova tarefa • {}", task.category),
            message,
            category: "Tarefas".into(),
            severity: Severity::Info,
            is_read: false,
            created_at: now.format("%Y-%m-%dT%H:%M:%S").to_string(),
        };
        self.repository
            .create_task_with_notification(&task, &notification)?;
        Ok(task)
    }
}

impl<R: TaskRepository> UpdateTask<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub fn execute(
        &self,
        id: &str,
        input: CreateTaskInput,
        now: NaiveDateTime,
    ) -> Result<Task, ApplicationError> {
        let existing = self
            .repository
            .get_task(id)?
            .ok_or(ApplicationError::NotFound)?;
        let mut updated = Task::create(
            id.to_owned(),
            input.title,
            input.description,
            input.category,
            input.due_at,
            now,
        )?
        .with_metadata(input.priority, input.tags)?;
        updated.update_progress_at(existing.progress, now);
        self.repository
            .save_task_at(&updated, &now.format("%Y-%m-%d %H:%M:%S").to_string())?;
        Ok(updated)
    }
}

impl<R: TaskRepository> DeleteTask<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub fn execute(&self, id: &str) -> Result<(), ApplicationError> {
        self.repository.delete_task(id)
    }
}

pub struct UpdateTaskProgress<R> {
    repository: R,
}

impl<R: TaskRepository> UpdateTaskProgress<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub fn execute(&self, id: &str, progress: u8) -> Result<Task, ApplicationError> {
        self.execute_at(id, progress, Local::now().naive_local())
    }

    pub fn execute_at(
        &self,
        id: &str,
        progress: u8,
        now: NaiveDateTime,
    ) -> Result<Task, ApplicationError> {
        let mut task = self
            .repository
            .get_task(id)?
            .ok_or(ApplicationError::NotFound)?;
        let progress = ProgressPercentage::new(progress)?;
        task.update_progress_at(progress, now);
        self.repository
            .save_task_at(&task, &now.format("%Y-%m-%d %H:%M:%S").to_string())?;
        Ok(task)
    }

    pub fn execute_at_with_notification<N: NotificationRepository>(
        &self,
        id: &str,
        progress: u8,
        notifications: &N,
        now: NaiveDateTime,
    ) -> Result<(Task, Option<Notification>), ApplicationError> {
        let existing = self
            .repository
            .get_task(id)?
            .ok_or(ApplicationError::NotFound)?;
        let previous_status = existing.status;
        let updated = self.execute_at(id, progress, now)?;
        let emitted = if previous_status != TaskStatus::Completed
            && updated.status == TaskStatus::Completed
        {
            let mut message = format!(
                "“{}” finalizada (100%) • Prioridade {}.",
                updated.title,
                priority_label(updated.priority)
            );
            if let Some(excerpt) = clip_excerpt(updated.description.as_deref(), 90) {
                message.push_str(&format!(" — {excerpt}"));
            }
            let notification = Notification {
                id: uuid::Uuid::new_v4().to_string(),
                title: format!("Tarefa concluída • {}", updated.category),
                message,
                category: "Tarefas".into(),
                severity: Severity::Success,
                is_read: false,
                created_at: now.format("%Y-%m-%dT%H:%M:%S").to_string(),
            };
            notifications.insert_notification(&notification)?;
            Some(notification)
        } else {
            None
        };
        Ok((updated, emitted))
    }
}

pub struct EvaluateDueNotifications<T, E, N> {
    task_repository: T,
    event_repository: E,
    notification_repository: N,
}

impl<T, E, N> EvaluateDueNotifications<T, E, N>
where
    T: TaskRepository,
    E: CalendarEventRepository,
    N: NotificationRepository,
{
    pub fn new(task_repository: T, event_repository: E, notification_repository: N) -> Self {
        Self {
            task_repository,
            event_repository,
            notification_repository,
        }
    }

    pub fn execute_at(&self, now: NaiveDateTime) -> Result<Vec<Notification>, ApplicationError> {
        let mut emitted = Vec::new();
        let created_at = now.format("%Y-%m-%dT%H:%M:%S").to_string();
        let recorded_at = now.format("%Y-%m-%d %H:%M:%S").to_string();

        let mut tasks = self.task_repository.list_tasks()?;
        for task in &mut tasks {
            if task.status == TaskStatus::Completed {
                continue;
            }
            let Some(due_raw) = task.due_at.clone() else {
                continue;
            };
            let Some(due_at) = parse_datetime(&due_raw) else {
                continue;
            };
            if due_at < now {
                if task.status != TaskStatus::Overdue {
                    task.update_progress_at(task.progress, now);
                    self.task_repository.save_task_at(task, &recorded_at)?;
                }
                let dedup_key = format!("task-overdue:{}:{}", task.id, due_raw);
                let overdue_minutes = (now - due_at).num_minutes().max(1);
                let overdue_hint = if overdue_minutes < 24 * 60 {
                    format!("há {}", format_duration_pt_br(overdue_minutes))
                } else {
                    format!("em {}", due_at.format("%d/%m/%Y às %H:%M"))
                };
                let mut message = format!(
                    "“{}” ({}) venceu {} • Progresso: {}%.",
                    task.title,
                    task.category,
                    overdue_hint,
                    task.progress.value()
                );
                if let Some(excerpt) = clip_excerpt(task.description.as_deref(), 90) {
                    message.push_str(&format!(" — {excerpt}"));
                }
                let notification = Notification {
                    id: uuid::Uuid::new_v4().to_string(),
                    title: format!(
                        "Tarefa atrasada • Prioridade {}",
                        priority_label(task.priority)
                    ),
                    message,
                    category: "Tarefas".into(),
                    severity: Severity::Error,
                    is_read: false,
                    created_at: created_at.clone(),
                };
                if self
                    .notification_repository
                    .record_reminder_once(&dedup_key, &notification)?
                {
                    emitted.push(notification);
                }
            } else if due_at - now <= Duration::minutes(30) {
                let dedup_key = format!("task-due-soon:{}:{}", task.id, due_raw);
                let remaining_mins = (due_at - now).num_minutes();
                let title = if remaining_mins <= 0 {
                    format!("Vence agora • Prioridade {}", priority_label(task.priority))
                } else {
                    format!(
                        "Prazo em {} • Prioridade {}",
                        format_duration_pt_br(remaining_mins),
                        priority_label(task.priority)
                    )
                };
                let mut message = format!(
                    "“{}” ({}) vence às {} • Progresso: {}%.",
                    task.title,
                    task.category,
                    due_at.format("%H:%M"),
                    task.progress.value()
                );
                if let Some(excerpt) = clip_excerpt(task.description.as_deref(), 90) {
                    message.push_str(&format!(" — {excerpt}"));
                }
                let notification = Notification {
                    id: uuid::Uuid::new_v4().to_string(),
                    title,
                    message,
                    category: "Tarefas".into(),
                    severity: Severity::Warning,
                    is_read: false,
                    created_at: created_at.clone(),
                };
                if self
                    .notification_repository
                    .record_reminder_once(&dedup_key, &notification)?
                {
                    emitted.push(notification);
                }
            }
        }

        let events = self.event_repository.list_events()?;
        for event in events {
            let Some(reminder_minutes) = event.reminder_minutes else {
                continue;
            };
            let (Some(starts_at), Some(ends_at)) = (
                parse_datetime(&event.starts_at),
                parse_datetime(&event.ends_at),
            ) else {
                continue;
            };
            let trigger_at = starts_at - Duration::minutes(i64::from(reminder_minutes));
            if trigger_at <= now && now <= ends_at {
                let dedup_key = format!(
                    "event-reminder:{}:{}:{}",
                    event.id, event.starts_at, reminder_minutes
                );
                let mins_until_start = (starts_at - now).num_minutes();
                let title = if mins_until_start <= 0 {
                    format!("Começando agora: {}", event.title)
                } else {
                    format!(
                        "Em {}: {}",
                        format_duration_pt_br(mins_until_start),
                        event.title
                    )
                };
                let mut message = format!(
                    "{} • {} – {}.",
                    event.category,
                    starts_at.format("%H:%M"),
                    ends_at.format("%H:%M")
                );
                if let Some(excerpt) = clip_excerpt(event.description.as_deref(), 90) {
                    message.push_str(&format!(" — {excerpt}"));
                }
                let notification = Notification {
                    id: uuid::Uuid::new_v4().to_string(),
                    title,
                    message,
                    category: "Agenda".into(),
                    severity: Severity::Warning,
                    is_read: false,
                    created_at: created_at.clone(),
                };
                if self
                    .notification_repository
                    .record_reminder_once(&dedup_key, &notification)?
                {
                    emitted.push(notification);
                }
            }
        }

        Ok(emitted)
    }
}

impl<R: NotificationRepository> MarkAllNotificationsRead<R> {
    pub fn new(notification_repository: R) -> Self {
        Self {
            notification_repository,
        }
    }

    pub fn execute(&self) -> Result<(), ApplicationError> {
        self.notification_repository.mark_all_read()
    }
}

impl<R: NotificationRepository> MarkNotificationRead<R> {
    pub fn new(notification_repository: R) -> Self {
        Self {
            notification_repository,
        }
    }
    pub fn execute(&self, id: &str) -> Result<(), ApplicationError> {
        self.notification_repository.mark_read(id)
    }
}

impl<R: NotificationRepository> DeleteNotification<R> {
    pub fn new(notification_repository: R) -> Self {
        Self {
            notification_repository,
        }
    }
    pub fn execute(&self, id: &str) -> Result<(), ApplicationError> {
        self.notification_repository.delete_notification(id)
    }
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

fn priority_label(priority: TaskPriority) -> &'static str {
    match priority {
        TaskPriority::High => "Alta",
        TaskPriority::Medium => "Média",
        TaskPriority::Low => "Baixa",
    }
}

fn clip_excerpt(value: Option<&str>, max_chars: usize) -> Option<String> {
    let compact = value?.split_whitespace().collect::<Vec<_>>().join(" ");
    if compact.is_empty() {
        return None;
    }
    let count = compact.chars().count();
    if count <= max_chars {
        Some(compact)
    } else {
        let clipped = compact
            .chars()
            .take(max_chars.saturating_sub(1))
            .collect::<String>();
        Some(format!("{}…", clipped.trim_end()))
    }
}

fn format_duration_pt_br(minutes: i64) -> String {
    if minutes >= 1440 {
        let days = minutes / 1440;
        if days == 1 {
            "1 dia".into()
        } else {
            format!("{days} dias")
        }
    } else if minutes >= 60 {
        let hours = minutes / 60;
        let rem = minutes % 60;
        if rem == 0 {
            format!("{hours}h")
        } else {
            format!("{hours}h {rem}min")
        }
    } else {
        format!("{} min", minutes.max(1))
    }
}

#[cfg(test)]
mod dashboard_tests {
    use super::{CreateTask, CreateTaskInput, GetDashboard, UpdateTaskProgress};
    use crate::{
        application::ports::{
            ApplicationError, CalendarEventRepository, NotificationRepository, SystemHealth,
            SystemHealthProvider, TaskCreationRepository, TaskRepository,
        },
        domain::{
            calendar_event::CalendarEvent,
            notification::{Notification, Severity},
            task::{Task, TaskPriority, TaskStatus},
            value_objects::ProgressPercentage,
        },
    };
    use chrono::NaiveDate;
    use std::sync::{Arc, Mutex};

    #[derive(Clone, Default)]
    struct Tasks {
        tasks: Arc<Mutex<Vec<Task>>>,
        created_notifications: Arc<Mutex<Vec<Notification>>>,
    }

    impl Tasks {
        fn with_tasks(tasks: Vec<Task>) -> Self {
            Self {
                tasks: Arc::new(Mutex::new(tasks)),
                created_notifications: Arc::new(Mutex::new(Vec::new())),
            }
        }
    }

    impl TaskRepository for Tasks {
        fn list_tasks(&self) -> Result<Vec<Task>, ApplicationError> {
            Ok(self.tasks.lock().unwrap().clone())
        }
        fn get_task(&self, id: &str) -> Result<Option<Task>, ApplicationError> {
            Ok(self
                .tasks
                .lock()
                .unwrap()
                .iter()
                .find(|task| task.id == id)
                .cloned())
        }
        fn save_task(&self, updated: &Task) -> Result<(), ApplicationError> {
            let mut tasks = self.tasks.lock().unwrap();
            let task = tasks
                .iter_mut()
                .find(|task| task.id == updated.id)
                .ok_or(ApplicationError::NotFound)?;
            *task = updated.clone();
            Ok(())
        }
    }

    impl TaskCreationRepository for Tasks {
        fn create_task_with_notification(
            &self,
            task: &Task,
            notification: &Notification,
        ) -> Result<(), ApplicationError> {
            self.tasks.lock().unwrap().push(task.clone());
            self.created_notifications
                .lock()
                .unwrap()
                .push(notification.clone());
            Ok(())
        }
    }
    struct Notifications;
    impl NotificationRepository for Notifications {
        fn list_notifications(&self) -> Result<Vec<Notification>, ApplicationError> {
            Ok(vec![Notification {
                id: "n1".into(),
                title: "Backup".into(),
                message: "Complete".into(),
                category: "Sistema".into(),
                severity: Severity::Success,
                is_read: false,
                created_at: "2026-12-01 10:00:00".into(),
            }])
        }
        fn mark_all_read(&self) -> Result<(), ApplicationError> {
            Ok(())
        }
        fn mark_read(&self, _: &str) -> Result<(), ApplicationError> {
            Ok(())
        }
        fn delete_notification(&self, _: &str) -> Result<(), ApplicationError> {
            Ok(())
        }
    }
    struct Health;
    impl SystemHealthProvider for Health {
        fn get_health(&self) -> Result<SystemHealth, ApplicationError> {
            Ok(SystemHealth {
                database_status: "available".into(),
                last_backup: None,
                app_version: "0.1.0".into(),
            })
        }
    }
    struct EmptyEvents;
    impl CalendarEventRepository for EmptyEvents {
        fn list_events(&self) -> Result<Vec<CalendarEvent>, ApplicationError> {
            Ok(Vec::new())
        }
        fn insert_event(&self, _: &CalendarEvent) -> Result<(), ApplicationError> {
            Ok(())
        }
        fn save_event(&self, _: &CalendarEvent) -> Result<(), ApplicationError> {
            Ok(())
        }
        fn delete_event(&self, _: &str) -> Result<(), ApplicationError> {
            Ok(())
        }
    }
    fn task(id: &str, category: &str, status: TaskStatus, due_at: Option<&str>) -> Task {
        Task {
            id: id.into(),
            title: id.into(),
            category: category.into(),
            description: None,
            progress: ProgressPercentage::new(if status == TaskStatus::Completed {
                100
            } else {
                25
            })
            .unwrap(),
            status,
            due_at: due_at.map(str::to_owned),
            priority: TaskPriority::Medium,
            tags: Vec::new(),
        }
    }

    #[test]
    fn aggregates_metrics_categories_upcoming_tasks_and_history_availability() {
        let tasks = Tasks::with_tasks(vec![
            task(
                "one",
                "Security",
                TaskStatus::Completed,
                Some("2026-12-14T09:00:00"),
            ),
            task(
                "two",
                "Reports",
                TaskStatus::InProgress,
                Some("2026-12-15T09:00:00"),
            ),
            task(
                "three",
                "Security",
                TaskStatus::Overdue,
                Some("2026-12-13T09:00:00"),
            ),
        ]);
        let use_case = GetDashboard::new(tasks, Notifications, Health, EmptyEvents);
        let now = NaiveDate::from_ymd_opt(2026, 12, 14)
            .unwrap()
            .and_hms_opt(12, 0, 0)
            .unwrap();

        let result = use_case.execute_at(now).unwrap();

        assert_eq!(
            (
                result.total_tasks,
                result.completed_tasks,
                result.in_progress_tasks,
                result.overdue_tasks
            ),
            (3, 1, 1, 1)
        );
        assert!((result.completion_rate - 100.0 / 3.0).abs() < 0.001);
        assert_eq!(
            result
                .categories
                .iter()
                .map(|item| (item.name.as_str(), item.count))
                .collect::<Vec<_>>(),
            vec![("Reports", 1), ("Security", 2)]
        );
        assert_eq!(
            result
                .upcoming_tasks
                .iter()
                .map(|item| item.id.as_str())
                .collect::<Vec<_>>(),
            vec!["two"]
        );
        assert!(!result.historical_data_available);
        assert_eq!(result.weekly_change, 0.0);
        assert!(!result.weekly_comparison_available);
    }

    #[test]
    fn empty_dashboard_has_zero_completion_rate() {
        let use_case = GetDashboard::new(Tasks::default(), Notifications, Health, EmptyEvents);
        let result = use_case.execute().unwrap();
        assert_eq!(result.total_tasks, 0);
        assert_eq!(result.completion_rate, 0.0);
        assert!(result.categories.is_empty());
        assert!(result.upcoming_tasks.is_empty());
    }

    #[test]
    fn create_task_persists_task_and_a_real_notification() {
        let repository = Tasks::default();
        let use_case = CreateTask::new(repository.clone());
        let now = NaiveDate::from_ymd_opt(2026, 12, 14)
            .unwrap()
            .and_hms_opt(12, 0, 0)
            .unwrap();

        let task = use_case
            .execute_at(
                CreateTaskInput {
                    title: "  Review logs  ".into(),
                    description: Some("  Review the latest logs  ".into()),
                    category: " Security ".into(),
                    due_at: None,
                    priority: TaskPriority::High,
                    tags: vec!["Urgente".into()],
                },
                now,
            )
            .unwrap();

        assert_eq!(task.title, "Review logs");
        assert_eq!(task.description.as_deref(), Some("Review the latest logs"));
        assert_eq!(task.priority, TaskPriority::High);
        assert_eq!(task.tags, vec!["Urgente"]);
        assert_eq!(repository.list_tasks().unwrap(), vec![task]);
        let notifications = repository.created_notifications.lock().unwrap();
        assert_eq!(notifications.len(), 1);
        assert_eq!(notifications[0].severity, Severity::Info);
        assert!(notifications[0].message.contains("Review logs"));
    }

    #[test]
    fn update_progress_persists_the_completed_status() {
        let repository = Tasks::with_tasks(vec![task(
            "task-1",
            "Reports",
            TaskStatus::InProgress,
            None,
        )]);
        let updated = UpdateTaskProgress::new(repository.clone())
            .execute("task-1", 100)
            .unwrap();
        assert_eq!(updated.status, TaskStatus::Completed);
        assert_eq!(updated.progress.value(), 100);
        assert_eq!(
            repository.get_task("task-1").unwrap().unwrap().status,
            TaskStatus::Completed
        );
    }
}
