use serde::{Deserialize, Serialize};

use super::value_objects::DomainError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalendarEvent {
    pub id: String,
    pub title: String,
    pub category: String,
    pub description: Option<String>,
    pub starts_at: String,
    pub ends_at: String,
    pub reminder_minutes: Option<u16>,
}

impl CalendarEvent {
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        id: String,
        title: String,
        category: String,
        description: Option<String>,
        starts_at: String,
        ends_at: String,
        reminder_minutes: Option<u16>,
    ) -> Result<Self, DomainError> {
        let title = title.trim().to_owned();
        let category = category.trim().to_owned();
        let description = description
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        if title.is_empty() || title.chars().count() > 120 {
            return Err(DomainError::InvalidTaskTitle);
        }
        if category.is_empty() || category.chars().count() > 60 {
            return Err(DomainError::InvalidTaskCategory);
        }
        if description
            .as_ref()
            .is_some_and(|value| value.chars().count() > 1000)
        {
            return Err(DomainError::InvalidTaskDescription);
        }
        let parsed_start =
            parse_datetime(starts_at.trim()).ok_or(DomainError::InvalidEventSchedule)?;
        let parsed_end = parse_datetime(ends_at.trim()).ok_or(DomainError::InvalidEventSchedule)?;
        if parsed_end <= parsed_start || reminder_minutes.is_some_and(|value| value > 10_080) {
            return Err(DomainError::InvalidEventSchedule);
        }
        Ok(Self {
            id,
            title,
            category,
            description,
            starts_at: parsed_start.format("%Y-%m-%dT%H:%M:%S").to_string(),
            ends_at: parsed_end.format("%Y-%m-%dT%H:%M:%S").to_string(),
            reminder_minutes,
        })
    }
}

fn parse_datetime(value: &str) -> Option<chrono::NaiveDateTime> {
    [
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%dT%H:%M",
        "%Y-%m-%d %H:%M",
    ]
    .iter()
    .find_map(|format| chrono::NaiveDateTime::parse_from_str(value, format).ok())
}

#[cfg(test)]
mod tests {
    use super::CalendarEvent;
    use crate::domain::value_objects::DomainError;

    #[test]
    fn creates_trimmed_event_and_rejects_invalid_interval() {
        let event = CalendarEvent::create(
            "event-1".into(),
            "  Reunião semanal  ".into(),
            "  Trabalho  ".into(),
            None,
            "2025-05-24T14:00".into(),
            "2025-05-24T15:00".into(),
            Some(30),
        )
        .unwrap();
        assert_eq!(event.title, "Reunião semanal");
        assert_eq!(event.category, "Trabalho");
        assert_eq!(event.starts_at, "2025-05-24T14:00:00");
        assert_eq!(event.ends_at, "2025-05-24T15:00:00");
        assert!(matches!(
            CalendarEvent::create(
                "event-2".into(),
                "Invalid".into(),
                "Work".into(),
                None,
                "2025-05-24T15:00".into(),
                "2025-05-24T14:00".into(),
                None,
            ),
            Err(DomainError::InvalidEventSchedule)
        ));
    }
}
