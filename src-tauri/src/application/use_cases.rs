use std::collections::BTreeMap;

use chrono::{Local, NaiveDateTime, Utc};
use serde::Serialize;

use crate::domain::{
    notification::Notification,
    task::{Task, TaskStatus},
};

use super::ports::{
    ApplicationError, NotificationRepository, SystemHealth, SystemHealthProvider,
    TaskCreationRepository, TaskRepository,
};
use crate::domain::{notification::Severity, value_objects::ProgressPercentage};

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
        let tasks = self.task_repository.list_tasks()?;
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
    pub historical_data_available: bool,
    pub tasks: Vec<Task>,
    pub categories: Vec<CategoryMetric>,
    pub notifications: Vec<Notification>,
    pub upcoming_tasks: Vec<Task>,
    pub system_health: SystemHealth,
}

pub struct GetDashboard<T, N, H> {
    task_repository: T,
    notification_repository: N,
    system_health_provider: H,
}

impl<T, N, H> GetDashboard<T, N, H>
where
    T: TaskRepository,
    N: NotificationRepository,
    H: SystemHealthProvider,
{
    pub fn new(task_repository: T, notification_repository: N, system_health_provider: H) -> Self {
        Self {
            task_repository,
            notification_repository,
            system_health_provider,
        }
    }

    pub fn execute(&self) -> Result<DashboardSnapshot, ApplicationError> {
        self.execute_at(chrono::Local::now().naive_local())
    }

    pub fn execute_at(&self, now: NaiveDateTime) -> Result<DashboardSnapshot, ApplicationError> {
        let tasks = self.task_repository.list_tasks()?;
        let notifications = self.notification_repository.list_notifications()?;
        let system_health = self.system_health_provider.get_health()?;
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
            weekly_change: 0.0,
            historical_data_available: false,
            tasks,
            categories,
            notifications,
            upcoming_tasks,
            system_health,
        })
    }
}

pub struct MarkAllNotificationsRead<R> {
    notification_repository: R,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateTaskInput {
    pub title: String,
    pub description: Option<String>,
    pub category: String,
    pub due_at: Option<String>,
}

pub struct CreateTask<R> {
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
        )
        .map_err(|error| ApplicationError::InvalidData(error.to_string()))?;
        let notification = Notification {
            id: uuid::Uuid::new_v4().to_string(),
            title: "Nova tarefa criada".into(),
            message: format!("{} foi adicionada às tarefas.", task.title),
            severity: Severity::Info,
            is_read: false,
            created_at: Utc::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        };
        self.repository
            .create_task_with_notification(&task, &notification)?;
        Ok(task)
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
        let mut task = self
            .repository
            .get_task(id)?
            .ok_or(ApplicationError::NotFound)?;
        let progress = ProgressPercentage::new(progress)
            .map_err(|error| ApplicationError::InvalidData(error.to_string()))?;
        task.update_progress(progress);
        self.repository.save_task(&task)?;
        Ok(task)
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
mod dashboard_tests {
    use super::{CreateTask, CreateTaskInput, GetDashboard, UpdateTaskProgress};
    use crate::{
        application::ports::{
            ApplicationError, NotificationRepository, SystemHealth, SystemHealthProvider,
            TaskCreationRepository, TaskRepository,
        },
        domain::{
            notification::{Notification, Severity},
            task::{Task, TaskStatus},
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
                severity: Severity::Success,
                is_read: false,
                created_at: "2026-12-01 10:00:00".into(),
            }])
        }
        fn mark_all_read(&self) -> Result<(), ApplicationError> {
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
        let use_case = GetDashboard::new(tasks, Notifications, Health);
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
    }

    #[test]
    fn empty_dashboard_has_zero_completion_rate() {
        let use_case = GetDashboard::new(Tasks::default(), Notifications, Health);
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
                },
                now,
            )
            .unwrap();

        assert_eq!(task.title, "Review logs");
        assert_eq!(task.description.as_deref(), Some("Review the latest logs"));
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
