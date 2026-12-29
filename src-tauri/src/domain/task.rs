use jiff::Timestamp;

use super::{
    time::{format_utc_rfc3339, now_utc, parse_timestamp_utc},
    value_objects::{DomainError, ProgressPercentage},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskStatus {
    NotStarted,
    InProgress,
    Completed,
    Overdue,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TaskPriority {
    High,
    #[default]
    Medium,
    Low,
}

#[derive(Debug, Clone, PartialEq, Eq)]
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
        now: Timestamp,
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
                let parsed = parse_timestamp_utc(&value).ok_or(DomainError::InvalidDueDate)?;
                Some(format_utc_rfc3339(parsed))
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

    /// Computes the effective task status dynamically at `now` (deriving `Overdue` at read time).
    pub fn effective_status_at(&self, now: Timestamp) -> TaskStatus {
        derive_status(self.progress, self.due_at.as_deref(), now)
    }

    /// Returns the non-derived base status for storage (`not_started` / `in_progress` / `completed`)
    /// so persisted rows never hold a stale `'overdue'` status.
    pub fn persisted_status(&self) -> TaskStatus {
        if self.progress.value() == 100 {
            TaskStatus::Completed
        } else if self.progress.value() == 0 {
            TaskStatus::NotStarted
        } else {
            TaskStatus::InProgress
        }
    }

    pub fn with_effective_status_at(mut self, now: Timestamp) -> Self {
        self.status = self.effective_status_at(now);
        self
    }

    pub fn update_progress(&mut self, progress: ProgressPercentage) {
        self.update_progress_at(progress, now_utc());
    }

    pub fn update_progress_at(&mut self, progress: ProgressPercentage, now: Timestamp) {
        self.progress = progress;
        self.status = derive_status(progress, self.due_at.as_deref(), now);
    }

    pub fn try_update_progress(&mut self, value: u8) -> Result<(), DomainError> {
        self.update_progress(ProgressPercentage::new(value)?);
        Ok(())
    }
}

pub fn derive_status(
    progress: ProgressPercentage,
    due_at: Option<&str>,
    now: Timestamp,
) -> TaskStatus {
    if progress.value() == 100 {
        TaskStatus::Completed
    } else if due_at
        .and_then(parse_timestamp_utc)
        .is_some_and(|due_at| due_at < now)
    {
        TaskStatus::Overdue
    } else if progress.value() == 0 {
        TaskStatus::NotStarted
    } else {
        TaskStatus::InProgress
    }
}

#[cfg(test)]
mod tests {
    use super::{Task, TaskPriority, TaskStatus};
    use crate::domain::{
        time::{add_days, now_utc, parse_timestamp_utc},
        value_objects::{DomainError, ProgressPercentage},
    };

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
    fn create_trims_fields_normalizes_utc_and_derives_initial_status_from_deadline() {
        let now = parse_timestamp_utc("2026-12-14T12:00:00Z").unwrap();
        let task = Task::create(
            "task-1".into(),
            "  Prepare report  ".into(),
            Some("  Details  ".into()),
            "  Reports  ".into(),
            Some("2026-12-14T13:00:00Z".into()),
            now,
        )
        .unwrap();

        assert_eq!(task.title, "Prepare report");
        assert_eq!(task.description.as_deref(), Some("Details"));
        assert_eq!(task.category, "Reports");
        assert_eq!(task.due_at.as_deref(), Some("2026-12-14T13:00:00Z"));
        assert_eq!(task.status, TaskStatus::NotStarted);

        let overdue = Task::create(
            "task-2".into(),
            "Past due".into(),
            None,
            "Reports".into(),
            Some("2026-12-14T11:59:00Z".into()),
            now,
        )
        .unwrap();
        assert_eq!(overdue.status, TaskStatus::Overdue);
        assert_eq!(overdue.persisted_status(), TaskStatus::NotStarted);
    }

    #[test]
    fn derives_overdue_dynamically_when_clock_advances_without_write() {
        let before = parse_timestamp_utc("2026-12-14T10:00:00Z").unwrap();
        let after = parse_timestamp_utc("2026-12-14T14:00:00Z").unwrap();
        let task = Task::create(
            "task-dyn".into(),
            "Deadline task".into(),
            None,
            "Reports".into(),
            Some("2026-12-14T12:00:00Z".into()),
            before,
        )
        .unwrap();

        assert_eq!(task.effective_status_at(before), TaskStatus::NotStarted);
        assert_eq!(task.effective_status_at(after), TaskStatus::Overdue);
    }

    #[test]
    fn creation_rejects_blank_title_or_category_and_malformed_date() {
        let now = now_utc();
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
        let now = parse_timestamp_utc("2026-12-14T12:00:00Z").unwrap();
        let mut task = Task::create(
            "task-1".into(),
            "Task".into(),
            None,
            "Reports".into(),
            Some("2026-12-14T11:00:00Z".into()),
            add_days(now, -1),
        )
        .unwrap();
        task.update_progress_at(ProgressPercentage::new(50).unwrap(), now);
        assert_eq!(task.status, TaskStatus::Overdue);
        task.update_progress_at(ProgressPercentage::new(100).unwrap(), now);
        assert_eq!(task.status, TaskStatus::Completed);
    }
}
