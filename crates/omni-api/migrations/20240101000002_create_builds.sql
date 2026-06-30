CREATE TABLE IF NOT EXISTS builds (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id  UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    status      TEXT NOT NULL DEFAULT 'queued',
    rootfs_url  TEXT,
    error_log   TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
