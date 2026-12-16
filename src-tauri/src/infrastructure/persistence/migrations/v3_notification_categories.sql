ALTER TABLE notifications ADD COLUMN category TEXT NOT NULL DEFAULT 'Sistema'
    CHECK (length(trim(category)) BETWEEN 1 AND 60);
