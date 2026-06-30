CREATE TABLE IF NOT EXISTS builds (
    id         TEXT PRIMARY KEY,
    project_id TEXT NOT NULL,
    status     TEXT NOT NULL DEFAULT 'queued',
    rootfs_url TEXT,
    error_log  TEXT,
    created_at TEXT NOT NULL,
    FOREIGN KEY (project_id) REFERENCES projects(id) ON DELETE CASCADE
);
