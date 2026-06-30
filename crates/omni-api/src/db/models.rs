use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use omni_common::types::{BuildStatus, Language, ProjectStatus, Tier};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct UserRow {
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub tier: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ProjectRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub language: String,
    pub status: String,
    pub tier: String,
    pub subdomain: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct BuildRow {
    pub id: Uuid,
    pub project_id: Uuid,
    pub status: String,
    pub rootfs_url: Option<String>,
    pub error_log: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ApiKeyRow {
    pub id: Uuid,
    pub user_id: Uuid,
    pub key_hash: String,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectWithBuilds {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub language: String,
    pub status: String,
    pub tier: String,
    pub subdomain: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub builds: Vec<BuildRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKeyResponse {
    pub id: Uuid,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

impl From<ApiKeyRow> for ApiKeyResponse {
    fn from(row: ApiKeyRow) -> Self {
        ApiKeyResponse {
            id: row.id,
            name: row.name,
            created_at: row.created_at,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct UserResponse {
    pub id: Uuid,
    pub email: String,
    pub tier: String,
    pub created_at: DateTime<Utc>,
}

impl From<UserRow> for UserResponse {
    fn from(row: UserRow) -> Self {
        UserResponse {
            id: row.id,
            email: row.email,
            tier: row.tier,
            created_at: row.created_at,
        }
    }
}

/// Helper methods for typed access
impl ProjectRow {
    pub fn language_enum(&self) -> Result<Language, String> {
        self.language.parse()
    }

    pub fn status_enum(&self) -> Result<ProjectStatus, String> {
        self.status.parse()
    }

    pub fn tier_enum(&self) -> Result<Tier, String> {
        self.tier.parse()
    }
}

impl BuildRow {
    pub fn status_enum(&self) -> Result<BuildStatus, String> {
        self.status.parse()
    }
}


