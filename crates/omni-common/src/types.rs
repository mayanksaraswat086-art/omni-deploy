use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub tier: Tier,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub language: Language,
    pub status: ProjectStatus,
    pub tier: Tier,
    pub subdomain: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Build {
    pub id: Uuid,
    pub project_id: Uuid,
    pub status: BuildStatus,
    pub rootfs_url: Option<String>,
    pub error_log: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub enum Language {
    #[default]
    NodeJs,
    Python,
    Rust,
    Go,
    Static,
    Ruby,
    Java,
    Generic,
}

impl std::fmt::Display for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Language::NodeJs => write!(f, "node"),
            Language::Python => write!(f, "python"),
            Language::Rust => write!(f, "rust"),
            Language::Go => write!(f, "go"),
            Language::Static => write!(f, "static"),
            Language::Ruby => write!(f, "ruby"),
            Language::Java => write!(f, "java"),
            Language::Generic => write!(f, "generic"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProjectStatus {
    Created,
    Deploying,
    Running,
    Stopped,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BuildStatus {
    Queued,
    Building,
    Succeeded,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub enum Tier {
    #[default]
    Free,
    Paid,
}

impl std::fmt::Display for ProjectStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProjectStatus::Created => write!(f, "created"),
            ProjectStatus::Deploying => write!(f, "deploying"),
            ProjectStatus::Running => write!(f, "running"),
            ProjectStatus::Stopped => write!(f, "stopped"),
            ProjectStatus::Failed => write!(f, "failed"),
        }
    }
}

impl std::fmt::Display for BuildStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BuildStatus::Queued => write!(f, "queued"),
            BuildStatus::Building => write!(f, "building"),
            BuildStatus::Succeeded => write!(f, "succeeded"),
            BuildStatus::Failed => write!(f, "failed"),
        }
    }
}

impl std::fmt::Display for Tier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Tier::Free => write!(f, "free"),
            Tier::Paid => write!(f, "paid"),
        }
    }
}

impl std::str::FromStr for Language {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "node" | "nodejs" => Ok(Language::NodeJs),
            "python" => Ok(Language::Python),
            "rust" => Ok(Language::Rust),
            "go" | "golang" => Ok(Language::Go),
            "static" | "staticfile" | "html" | "static-site" => Ok(Language::Static),
            "ruby" => Ok(Language::Ruby),
            "java" => Ok(Language::Java),
            "generic" => Ok(Language::Generic),
            _ => Err(format!("Unknown language: {}", s)),
        }
    }
}

impl std::str::FromStr for ProjectStatus {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "created" => Ok(ProjectStatus::Created),
            "deploying" => Ok(ProjectStatus::Deploying),
            "running" => Ok(ProjectStatus::Running),
            "stopped" => Ok(ProjectStatus::Stopped),
            "failed" => Ok(ProjectStatus::Failed),
            _ => Err(format!("Unknown project status: {}", s)),
        }
    }
}

impl std::str::FromStr for BuildStatus {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "queued" => Ok(BuildStatus::Queued),
            "building" => Ok(BuildStatus::Building),
            "succeeded" => Ok(BuildStatus::Succeeded),
            "failed" => Ok(BuildStatus::Failed),
            _ => Err(format!("Unknown build status: {}", s)),
        }
    }
}

impl std::str::FromStr for Tier {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "free" => Ok(Tier::Free),
            "paid" | "pro" => Ok(Tier::Paid),
            _ => Err(format!("Unknown tier: {}", s)),
        }
    }
}

impl Tier {
    pub fn max_idle_seconds(&self) -> u64 {
        match self {
            Tier::Free => 20 * 60,
            Tier::Paid => u64::MAX,
        }
    }

    pub fn max_idle_duration(&self) -> std::time::Duration {
        match self {
            Tier::Free => std::time::Duration::from_secs(20 * 60),
            Tier::Paid => std::time::Duration::MAX,
        }
    }

    pub fn mem_size_mib(&self) -> u64 {
        match self {
            Tier::Free => 256,
            Tier::Paid => 1024,
        }
    }

    pub fn vcpu_count(&self) -> u8 {
        match self {
            Tier::Free => 1,
            Tier::Paid => 2,
        }
    }
}
