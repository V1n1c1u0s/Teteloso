use chrono::{Local, NaiveDateTime};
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskPriority {
    High,
    Medium,
    Low,
}

impl Default for TaskPriority {
    fn default() -> Self {
        Self::Medium
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub category: String,
    pub description: Option<String>,
    pub progress: ProgressPercentage,
    pub status: TaskStatus,
    pub due_at: Option<String>,
    pub priority: TaskPriority,
    pub tags: Vec<String>,
}

impl Task {
    pub fn create(
        id: String,
        title: String,
        description: Option<String>,
        category: String,
        due_at: Option<String>,
        now: NaiveDateTime,
    ) -> Result<Self, DomainError> {
        let title = title.trim().to_owned();
        if title.is_empty() || title.chars().count() > 120 {
            return Err(DomainError::InvalidTaskTitle);
        }

        let category = category.trim().to_owned();
        if category.is_empty() || category.chars().count() > 60 {
            return Err(DomainError::InvalidTaskCategory);
        }

        let description = description
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        if description
            .as_ref()
            .is_some_and(|value| value.chars().count() > 1000)
        {
            return Err(DomainError::InvalidTaskDescription);
        }

        let due_at = match due_at
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
        {
            Some(value) => {
                let parsed = parse_datetime(&value).ok_or(DomainError::InvalidDueDate)?;
                Some(parsed.format("%Y-%m-%dT%H:%M:%S").to_string())
            }
            None => None,
        };

        let progress = ProgressPercentage::new(0)?;
        let status = derive_status(progress, due_at.as_deref(), now);
        Ok(Self {
            id,
            title,
            description,
            category,
            progress,
            status,
            due_at,
            priority: TaskPriority::Medium,
            tags: Vec::new(),
        })
    }

    pub fn with_metadata(
        mut self,
        priority: TaskPriority,
        tags: Vec<String>,
    ) -> Result<Self, DomainError> {
        let tags = tags
            .into_iter()
            .map(|tag| tag.trim().to_owned())
            .collect::<Vec<_>>();
        if tags.len() > 10
            || tags
                .iter()
                .any(|tag| tag.is_empty() || tag.chars().count() > 40)
            || tags.iter().collect::<std::collections::HashSet<_>>().len() != tags.len()
        {
            return Err(DomainError::InvalidTaskTags);
        }
        self.priority = priority;
        self.tags = tags;
        Ok(self)
    }

    pub fn update_progress(&mut self, progress: ProgressPercentage) {
        self.update_progress_at(progress, Local::now().naive_local());
    }

    pub fn update_progress_at(&mut self, progress: ProgressPercentage, now: NaiveDateTime) {
        self.progress = progress;
        self.status = derive_status(progress, self.due_at.as_deref(), now);
    }

    pub fn try_update_progress(&mut self, value: u8) -> Result<(), DomainError> {
        self.update_progress(ProgressPercentage::new(value)?);
        Ok(())
    }
}

fn derive_status(
    progress: ProgressPercentage,
    due_at: Option<&str>,
    now: NaiveDateTime,
) -> TaskStatus {
    if progress.value() == 100 {
        TaskStatus::Completed
    } else if due_at
        .and_then(parse_datetime)
        .is_some_and(|due_at| due_at < now)
    {
        TaskStatus::Overdue
    } else if progress.value() == 0 {
        TaskStatus::NotStarted
    } else {
        TaskStatus::InProgress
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
mod tests {
    use super::{Task, TaskPriority, TaskStatus};
    use crate::domain::value_objects::{DomainError, ProgressPercentage};

    #[test]
    fn completion_is_derived_from_progress() {
        let mut task = Task {
            id: "task-1".into(),
            title: "Prepare report".into(),
            category: "Reports".into(),
            description: None,
            progress: ProgressPercentage::new(50).unwrap(),
            status: TaskStatus::InProgress,
            due_at: None,
            priority: TaskPriority::Medium,
            tags: Vec::new(),
        };

        task.try_update_progress(100).unwrap();

        assert_eq!(task.status, TaskStatus::Completed);
    }

    #[test]
    fn create_trims_fields_and_derives_initial_status_from_deadline() {
        let now = chrono::NaiveDate::from_ymd_opt(2026, 12, 14)
            .unwrap()
            .and_hms_opt(12, 0, 0)
            .unwrap();
        let task = Task::create(
            "task-1".into(),
            "  Prepare report  ".into(),
            Some("  Details  ".into()),
            "  Reports  ".into(),
            Some("2026-12-14T13:00".into()),
            now,
        )
        .unwrap();

        assert_eq!(task.title, "Prepare report");
        assert_eq!(task.description.as_deref(), Some("Details"));
        assert_eq!(task.category, "Reports");
        assert_eq!(task.due_at.as_deref(), Some("2026-12-14T13:00:00"));
        assert_eq!(task.status, TaskStatus::NotStarted);

        let overdue = Task::create(
            "task-2".into(),
            "Past due".into(),
            None,
            "Reports".into(),
            Some("2026-12-14T11:59".into()),
            now,
        )
        .unwrap();
        assert_eq!(overdue.status, TaskStatus::Overdue);
    }

    #[test]
    fn creation_rejects_blank_title_or_category_and_malformed_date() {
        let now = chrono::Local::now().naive_local();
        assert!(matches!(
            Task::create("id".into(), "  ".into(), None, "Reports".into(), None, now),
            Err(DomainError::InvalidTaskTitle)
        ));
        assert!(matches!(
            Task::create("id".into(), "Valid".into(), None, " ".into(), None, now),
            Err(DomainError::InvalidTaskCategory)
        ));
        assert!(matches!(
            Task::create(
                "id".into(),
                "Valid".into(),
                None,
                "Reports".into(),
                Some("tomorrow".into()),
                now
            ),
            Err(DomainError::InvalidDueDate)
        ));
    }

    #[test]
    fn progress_updates_derive_completed_and_overdue_statuses() {
        let now = chrono::NaiveDate::from_ymd_opt(2026, 12, 14)
            .unwrap()
            .and_hms_opt(12, 0, 0)
            .unwrap();
        let mut task = Task::create(
            "task-1".into(),
            "Task".into(),
            None,
            "Reports".into(),
            Some("2026-12-14T11:00".into()),
            now - chrono::Duration::days(1),
        )
        .unwrap();
        task.update_progress_at(ProgressPercentage::new(50).unwrap(), now);
        assert_eq!(task.status, TaskStatus::Overdue);
        task.update_progress_at(ProgressPercentage::new(100).unwrap(), now);
        assert_eq!(task.status, TaskStatus::Completed);
    }
}
