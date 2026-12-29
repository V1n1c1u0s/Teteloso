use super::{
    time::{format_utc_rfc3339, parse_timestamp_utc},
    value_objects::DomainError,
};

#[derive(Debug, Clone, PartialEq, Eq)]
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
            return Err(DomainError::InvalidEventTitle);
        }
        if category.is_empty() || category.chars().count() > 60 {
            return Err(DomainError::InvalidEventCategory);
        }
        if description
            .as_ref()
            .is_some_and(|value| value.chars().count() > 1000)
        {
            return Err(DomainError::InvalidEventDescription);
        }
        let parsed_start =
            parse_timestamp_utc(starts_at.trim()).ok_or(DomainError::InvalidEventSchedule)?;
        let parsed_end =
            parse_timestamp_utc(ends_at.trim()).ok_or(DomainError::InvalidEventSchedule)?;
        if parsed_end <= parsed_start || reminder_minutes.is_some_and(|value| value > 10_080) {
            return Err(DomainError::InvalidEventSchedule);
        }
        Ok(Self {
            id,
            title,
            category,
            description,
            starts_at: format_utc_rfc3339(parsed_start),
            ends_at: format_utc_rfc3339(parsed_end),
            reminder_minutes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::CalendarEvent;
    use crate::domain::value_objects::DomainError;

    #[test]
    fn creates_trimmed_utc_event_and_emits_event_specific_domain_errors() {
        let event = CalendarEvent::create(
            "event-1".into(),
            "  Reunião semanal  ".into(),
            "  Trabalho  ".into(),
            None,
            "2025-05-24T14:00:00Z".into(),
            "2025-05-24T15:00:00Z".into(),
            Some(30),
        )
        .unwrap();
        assert_eq!(event.title, "Reunião semanal");
        assert_eq!(event.category, "Trabalho");
        assert_eq!(event.starts_at, "2025-05-24T14:00:00Z");
        assert_eq!(event.ends_at, "2025-05-24T15:00:00Z");

        assert!(matches!(
            CalendarEvent::create(
                "event-2".into(),
                "   ".into(),
                "Work".into(),
                None,
                "2025-05-24T14:00:00Z".into(),
                "2025-05-24T15:00:00Z".into(),
                None,
            ),
            Err(DomainError::InvalidEventTitle)
        ));
        assert!(matches!(
            CalendarEvent::create(
                "event-3".into(),
                "Valid".into(),
                "   ".into(),
                None,
                "2025-05-24T14:00:00Z".into(),
                "2025-05-24T15:00:00Z".into(),
                None,
            ),
            Err(DomainError::InvalidEventCategory)
        ));
        assert!(matches!(
            CalendarEvent::create(
                "event-4".into(),
                "Valid".into(),
                "Work".into(),
                Some("x".repeat(1001)),
                "2025-05-24T14:00:00Z".into(),
                "2025-05-24T15:00:00Z".into(),
                None,
            ),
            Err(DomainError::InvalidEventDescription)
        ));
        assert!(matches!(
            CalendarEvent::create(
                "event-5".into(),
                "Invalid".into(),
                "Work".into(),
                None,
                "2025-05-24T15:00:00Z".into(),
                "2025-05-24T14:00:00Z".into(),
                None,
            ),
            Err(DomainError::InvalidEventSchedule)
        ));
    }
}
