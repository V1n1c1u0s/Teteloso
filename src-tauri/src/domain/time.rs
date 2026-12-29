use jiff::{civil, tz::TimeZone, SignedDuration, Timestamp};

pub fn now_utc() -> Timestamp {
    Timestamp::now()
}

pub fn format_utc_rfc3339(timestamp: Timestamp) -> String {
    timestamp.strftime("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// Parses an RFC 3339 UTC/offset timestamp or a legacy naive local timestamp
/// (`YYYY-MM-DD[T ]HH:MM[:SS[.fff]]`) and normalizes it to a UTC `Timestamp`.
pub fn parse_timestamp_utc(value: &str) -> Option<Timestamp> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }

    // RFC 3339 with explicit Z or numeric offset (e.g. 2026-12-29T18:00:00Z or -03:00).
    if let Ok(timestamp) = trimmed.parse::<Timestamp>() {
        return Some(timestamp);
    }

    // Legacy naive local date-time (space or T separator, with or without seconds).
    let normalized = if trimmed.contains(' ') && !trimmed.contains('T') {
        trimmed.replacen(' ', "T", 1)
    } else {
        trimmed.to_owned()
    };

    let civil_dt = normalized.parse::<civil::DateTime>().ok()?;
    civil_dt
        .to_zoned_datetime(TimeZone::system())
        .ok()
        .map(|zoned| zoned.timestamp())
}

pub fn local_date_from_utc(timestamp: Timestamp) -> civil::Date {
    timestamp.to_zoned_datetime(TimeZone::system()).date()
}

pub fn local_date_key(timestamp: Timestamp) -> String {
    local_date_from_utc(timestamp)
        .strftime("%Y-%m-%d")
        .to_string()
}

pub fn parse_ymd(value: &str) -> Option<civil::Date> {
    value.trim().parse::<civil::Date>().ok()
}

pub fn add_days(timestamp: Timestamp, days: i64) -> Timestamp {
    timestamp
        .saturating_add(SignedDuration::from_secs(days.saturating_mul(86_400)))
        .unwrap_or(timestamp)
}

pub fn add_hours(timestamp: Timestamp, hours: i64) -> Timestamp {
    timestamp
        .saturating_add(SignedDuration::from_secs(hours.saturating_mul(3_600)))
        .unwrap_or(timestamp)
}

pub fn add_minutes(timestamp: Timestamp, minutes: i64) -> Timestamp {
    timestamp
        .saturating_add(SignedDuration::from_secs(minutes.saturating_mul(60)))
        .unwrap_or(timestamp)
}

pub fn minutes_between(later: Timestamp, earlier: Timestamp) -> i64 {
    later.duration_since(earlier).as_secs() / 60
}

pub fn format_local_hm(timestamp: Timestamp) -> String {
    timestamp
        .to_zoned_datetime(TimeZone::system())
        .strftime("%H:%M")
        .to_string()
}

pub fn format_local_dmy(timestamp: Timestamp) -> String {
    timestamp
        .to_zoned_datetime(TimeZone::system())
        .strftime("%d/%m/%Y")
        .to_string()
}

pub fn format_local_dm_hm(timestamp: Timestamp) -> String {
    timestamp
        .to_zoned_datetime(TimeZone::system())
        .strftime("%d/%m às %H:%M")
        .to_string()
}

pub fn format_local_dmy_hm(timestamp: Timestamp) -> String {
    timestamp
        .to_zoned_datetime(TimeZone::system())
        .strftime("%d/%m/%Y %H:%M")
        .to_string()
}

pub fn format_local_dmy_at_hm(timestamp: Timestamp) -> String {
    timestamp
        .to_zoned_datetime(TimeZone::system())
        .strftime("%d/%m/%Y às %H:%M")
        .to_string()
}

pub fn format_compact_utc_stamp(timestamp: Timestamp) -> String {
    timestamp.strftime("%Y%m%d%H%M%S").to_string()
}

#[cfg(test)]
mod tests {
    use super::{format_utc_rfc3339, parse_timestamp_utc};

    #[test]
    fn parses_rfc3339_utc_and_offset_timestamps_deterministically() {
        let utc = parse_timestamp_utc("2026-12-29T18:30:00Z").unwrap();
        let with_offset = parse_timestamp_utc("2026-12-29T15:30:00-03:00").unwrap();
        assert_eq!(utc, with_offset);
        assert_eq!(format_utc_rfc3339(utc), "2026-12-29T18:30:00Z");
    }

    #[test]
    fn parses_legacy_naive_local_timestamps_and_rejects_garbage() {
        assert!(parse_timestamp_utc("2026-12-29T14:30:00").is_some());
        assert!(parse_timestamp_utc("2026-12-29 14:30:00").is_some());
        assert!(parse_timestamp_utc("2026-12-29T14:30").is_some());
        assert!(parse_timestamp_utc("not-a-timestamp").is_none());
        assert!(parse_timestamp_utc("   ").is_none());
    }
}
