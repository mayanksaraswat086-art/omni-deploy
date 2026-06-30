use sqlx::SqlitePool;
use uuid::Uuid;

use super::models::*;

// ─── Users ──────────────────────────────────────────────

pub async fn create_user(pool: &SqlitePool, email: &str, password_hash: &str) -> Result<UserRow, sqlx::Error> {
    let id = Uuid::new_v4();
    let now = chrono::Utc::now().to_rfc3339();
    sqlx::query_as::<_, UserRow>(
        "INSERT INTO users (id, email, password_hash, created_at) VALUES ($1, $2, $3, $4) RETURNING *",
    )
    .bind(id.to_string())
    .bind(email)
    .bind(password_hash)
    .bind(&now)
    .fetch_one(pool)
    .await
}

pub async fn find_user_by_email(pool: &SqlitePool, email: &str) -> Result<Option<UserRow>, sqlx::Error> {
    sqlx::query_as::<_, UserRow>("SELECT * FROM users WHERE email = $1")
        .bind(email)
        .fetch_optional(pool)
        .await
}

pub async fn find_user_by_id(pool: &SqlitePool, id: Uuid) -> Result<Option<UserRow>, sqlx::Error> {
    sqlx::query_as::<_, UserRow>("SELECT * FROM users WHERE id = $1")
        .bind(id.to_string())
        .fetch_optional(pool)
        .await
}

// ─── Projects ───────────────────────────────────────────

pub async fn create_project(
    pool: &SqlitePool,
    user_id: Uuid,
    name: &str,
    language: &str,
    subdomain: &str,
) -> Result<ProjectRow, sqlx::Error> {
    let id = Uuid::new_v4();
    let now = chrono::Utc::now().to_rfc3339();
    sqlx::query_as::<_, ProjectRow>(
        "INSERT INTO projects (id, user_id, name, language, subdomain, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING *",
    )
    .bind(id.to_string())
    .bind(user_id.to_string())
    .bind(name)
    .bind(language)
    .bind(subdomain)
    .bind(&now)
    .bind(&now)
    .fetch_one(pool)
    .await
}

pub async fn find_project_by_id(pool: &SqlitePool, id: Uuid) -> Result<Option<ProjectRow>, sqlx::Error> {
    sqlx::query_as::<_, ProjectRow>("SELECT * FROM projects WHERE id = $1")
        .bind(id.to_string())
        .fetch_optional(pool)
        .await
}

pub async fn find_projects_by_user(pool: &SqlitePool, user_id: Uuid) -> Result<Vec<ProjectRow>, sqlx::Error> {
    sqlx::query_as::<_, ProjectRow>(
        "SELECT * FROM projects WHERE user_id = $1 ORDER BY created_at DESC",
    )
    .bind(user_id.to_string())
    .fetch_all(pool)
    .await
}

pub async fn find_projects_by_subdomain(pool: &SqlitePool, subdomain: &str) -> Result<Option<ProjectRow>, sqlx::Error> {
    sqlx::query_as::<_, ProjectRow>("SELECT * FROM projects WHERE subdomain = $1")
        .bind(subdomain)
        .fetch_optional(pool)
        .await
}

pub async fn delete_project(pool: &SqlitePool, id: Uuid) -> Result<u64, sqlx::Error> {
    sqlx::query("DELETE FROM projects WHERE id = $1")
        .bind(id.to_string())
        .execute(pool)
        .await
        .map(|r| r.rows_affected())
}

pub async fn update_project_status(pool: &SqlitePool, id: Uuid, status: &str) -> Result<ProjectRow, sqlx::Error> {
    let now = chrono::Utc::now().to_rfc3339();
    sqlx::query_as::<_, ProjectRow>(
        "UPDATE projects SET status = $1, updated_at = $2 WHERE id = $3 RETURNING *",
    )
    .bind(status)
    .bind(&now)
    .bind(id.to_string())
    .fetch_one(pool)
    .await
}

// ─── Builds ─────────────────────────────────────────────

pub async fn find_build_by_id(pool: &SqlitePool, id: Uuid) -> Result<Option<BuildRow>, sqlx::Error> {
    sqlx::query_as::<_, BuildRow>("SELECT * FROM builds WHERE id = $1")
        .bind(id.to_string())
        .fetch_optional(pool)
        .await
}

pub async fn update_build_status(
    pool: &SqlitePool,
    id: Uuid,
    status: &str,
    rootfs_url: Option<&str>,
    error_log: Option<&str>,
) -> Result<BuildRow, sqlx::Error> {
    sqlx::query_as::<_, BuildRow>(
        "UPDATE builds SET status = $1, rootfs_url = $2, error_log = $3 WHERE id = $4 RETURNING *",
    )
    .bind(status)
    .bind(rootfs_url)
    .bind(error_log)
    .bind(id.to_string())
    .fetch_one(pool)
    .await
}

pub async fn find_builds_by_project(pool: &SqlitePool, project_id: Uuid) -> Result<Vec<BuildRow>, sqlx::Error> {
    sqlx::query_as::<_, BuildRow>(
        "SELECT * FROM builds WHERE project_id = $1 ORDER BY created_at DESC",
    )
    .bind(project_id.to_string())
    .fetch_all(pool)
    .await
}

pub async fn create_build(pool: &SqlitePool, project_id: Uuid) -> Result<BuildRow, sqlx::Error> {
    let id = Uuid::new_v4();
    let now = chrono::Utc::now().to_rfc3339();
    sqlx::query_as::<_, BuildRow>(
        "INSERT INTO builds (id, project_id, created_at) VALUES ($1, $2, $3) RETURNING *",
    )
    .bind(id.to_string())
    .bind(project_id.to_string())
    .bind(&now)
    .fetch_one(pool)
    .await
}

// ─── API Keys ───────────────────────────────────────────

pub async fn create_api_key(pool: &SqlitePool, user_id: Uuid, key_hash: &str, name: &str) -> Result<ApiKeyRow, sqlx::Error> {
    let id = Uuid::new_v4();
    let now = chrono::Utc::now().to_rfc3339();
    sqlx::query_as::<_, ApiKeyRow>(
        "INSERT INTO api_keys (id, user_id, key_hash, name, created_at) VALUES ($1, $2, $3, $4, $5) RETURNING *",
    )
    .bind(id.to_string())
    .bind(user_id.to_string())
    .bind(key_hash)
    .bind(name)
    .bind(&now)
    .fetch_one(pool)
    .await
}

pub async fn find_api_key_by_key_hash(
    pool: &sqlx::SqlitePool,
    key_hash: &str,
) -> Result<Option<ApiKeyRow>, sqlx::Error> {
    sqlx::query_as::<_, ApiKeyRow>(
        "SELECT id, user_id, key_hash, name, created_at FROM api_keys WHERE key_hash = $1",
    )
    .bind(key_hash)
    .fetch_optional(pool)
    .await
}

pub async fn delete_api_key(
    pool: &SqlitePool,
    key_id: Uuid,
    user_id: Uuid,
) -> Result<u64, sqlx::Error> {
    sqlx::query("DELETE FROM api_keys WHERE id = $1 AND user_id = $2")
        .bind(key_id.to_string())
        .bind(user_id.to_string())
        .execute(pool)
        .await
        .map(|r| r.rows_affected())
}

pub async fn find_api_keys_by_user(pool: &SqlitePool, user_id: Uuid) -> Result<Vec<ApiKeyRow>, sqlx::Error> {
    sqlx::query_as::<_, ApiKeyRow>(
        "SELECT * FROM api_keys WHERE user_id = $1 ORDER BY created_at DESC",
    )
    .bind(user_id.to_string())
    .fetch_all(pool)
    .await
}
