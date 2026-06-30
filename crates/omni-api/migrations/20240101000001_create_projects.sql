CREATE TABLE IF NOT EXISTS projects (
    id         TEXT PRIMARY KEY,
    user_id    TEXT NOT NULL,
    name       TEXT NOT NULL,
    language   TEXT NOT NULL DEFAULT 'node',
    status     TEXT NOT NULL DEFAULT 'created',
    tier       TEXT NOT NULL DEFAULT 'free',
    subdomain  TEXT NOT NULL UNIQUE,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);
