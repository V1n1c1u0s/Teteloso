ALTER TABLE tasks ADD COLUMN priority TEXT NOT NULL DEFAULT 'medium'
    CHECK (priority IN ('high', 'medium', 'low'));

CREATE TABLE task_tags (
    task_id TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    tag TEXT NOT NULL CHECK (length(trim(tag)) BETWEEN 1 AND 40),
    PRIMARY KEY (task_id, tag)
);

CREATE INDEX idx_task_tags_tag ON task_tags(tag);

CREATE TABLE calendar_events (
    id TEXT PRIMARY KEY NOT NULL,
    title TEXT NOT NULL CHECK (length(trim(title)) BETWEEN 1 AND 120),
    category TEXT NOT NULL CHECK (length(trim(category)) BETWEEN 1 AND 60),
    description TEXT,
    starts_at TEXT NOT NULL,
    ends_at TEXT NOT NULL,
    reminder_minutes INTEGER CHECK (reminder_minutes IS NULL OR reminder_minutes BETWEEN 0 AND 10080),
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CHECK (datetime(ends_at) > datetime(starts_at))
);

CREATE INDEX idx_calendar_events_starts_at ON calendar_events(starts_at);

CREATE TABLE task_history (
    id TEXT PRIMARY KEY NOT NULL,
    task_id TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    progress INTEGER NOT NULL CHECK (progress BETWEEN 0 AND 100),
    status TEXT NOT NULL CHECK (status IN ('not_started', 'in_progress', 'completed', 'overdue')),
    recorded_at TEXT NOT NULL
);

CREATE INDEX idx_task_history_recorded_at ON task_history(recorded_at);
