CREATE TABLE task_activity (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    task_id INTEGER NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
    activity_type TEXT NOT NULL,
    from_status TEXT,
    to_status TEXT,
    source TEXT NOT NULL DEFAULT 'manual'
        CHECK (source IN ('manual', 'agent_reported', 'observed')),
    details TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_task_activity_task_created ON task_activity(task_id, created_at, id);
CREATE UNIQUE INDEX idx_reviews_one_pending_per_task ON reviews(task_id) WHERE status = 'pending';
