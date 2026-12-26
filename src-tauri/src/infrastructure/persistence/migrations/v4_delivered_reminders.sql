CREATE TABLE IF NOT EXISTS delivered_reminders (
    dedup_key TEXT PRIMARY KEY NOT NULL,
    delivered_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS app_preferences (
    key TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL
);
