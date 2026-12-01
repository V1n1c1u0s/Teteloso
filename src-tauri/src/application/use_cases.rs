use serde::Serialize;

use crate::domain::task::TaskStatus;

use super::ports::{ApplicationError, TaskRepository};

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
