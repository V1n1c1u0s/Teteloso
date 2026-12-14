use serde::{Deserialize, Serialize};

use super::value_objects::{DomainError, ProgressPercentage};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    NotStarted,
    InProgress,
    Completed,
    Overdue,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub category: String,
    pub progress: ProgressPercentage,
    pub status: TaskStatus,
    pub due_at: Option<String>,
}

impl Task {
    pub fn update_progress(&mut self, progress: ProgressPercentage) {
        self.progress = progress;
        self.status = if progress.value() == 100 {
            TaskStatus::Completed
        } else if progress.value() == 0 {
            TaskStatus::NotStarted
        } else {
            TaskStatus::InProgress
        };
    }

    pub fn try_update_progress(&mut self, value: u8) -> Result<(), DomainError> {
        self.update_progress(ProgressPercentage::new(value)?);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Task, TaskStatus};
    use crate::domain::value_objects::ProgressPercentage;

    #[test]
    fn completion_is_derived_from_progress() {
        let mut task = Task {
            id: "task-1".into(),
            title: "Prepare report".into(),
            category: "Reports".into(),
            progress: ProgressPercentage::new(50).unwrap(),
            status: TaskStatus::InProgress,
            due_at: None,
        };

        task.try_update_progress(100).unwrap();

        assert_eq!(task.status, TaskStatus::Completed);
    }
}
