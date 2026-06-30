pub mod auth;
pub mod config;
pub mod db;
pub mod routes;

use axum::Json;
use serde::Serialize;

#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::SqlitePool,
    pub config: config::ApiConfig,
    pub _vm_pool: std::sync::Arc<omni_runtime::VmPool>,
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

pub type ApiResult<T> = Result<Json<T>, (axum::http::StatusCode, Json<ErrorResponse>)>;
