CREATE TABLE tasks_v5 (
    id TEXT PRIMARY KEY NOT NULL,
    title TEXT NOT NULL CHECK (length(trim(title)) BETWEEN 1 AND 120),
    description TEXT CHECK (description IS NULL OR length(trim(description)) <= 1000),
    category TEXT NOT NULL CHECK (length(trim(category)) BETWEEN 1 AND 60),
    progress INTEGER NOT NULL DEFAULT 0 CHECK (progress BETWEEN 0 AND 100),
    status TEXT NOT NULL CHECK (status IN ('not_started', 'in_progress', 'completed', 'overdue')),
    due_at TEXT CHECK (due_at IS NULL OR datetime(due_at) IS NOT NULL),
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    priority TEXT NOT NULL DEFAULT 'medium' CHECK (priority IN ('high', 'medium', 'low'))
);

INSERT INTO tasks_v5 (
    id,
    title,
    description,
    category,
    progress,
    status,
    due_at,
    created_at,
    updated_at,
    priority
)
SELECT
    id,
    title,
    description,
    category,
    progress,
    status,
    due_at,
    created_at,
    updated_at,
    priority
FROM tasks;

DROP TABLE tasks;

ALTER TABLE tasks_v5 RENAME TO tasks;

CREATE INDEX IF NOT EXISTS idx_tasks_status ON tasks(status);
CREATE INDEX IF NOT EXISTS idx_tasks_due_at ON tasks(due_at);
