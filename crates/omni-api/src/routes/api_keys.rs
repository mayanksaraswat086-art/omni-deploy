use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use rand::Rng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::auth::AuthenticatedUser;
use crate::db::{models::ApiKeyResponse, queries};
use crate::{ApiResult, AppState, ErrorResponse};

#[derive(Debug, Deserialize)]
pub struct CreateApiKeyRequest {
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct CreateApiKeyResponse {
    pub key: ApiKeyResponse,
    pub raw_token: String,
}

pub async fn create_api_key(
    auth: AuthenticatedUser,
    State(state): State<AppState>,
    Json(req): Json<CreateApiKeyRequest>,
) -> ApiResult<CreateApiKeyResponse> {
    if req.name.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse { error: "API key name is required".into() }),
        ));
    }

    // Generate a random API key
    let raw_token: String = rand::thread_rng()
        .sample_iter(&rand::distributions::Alphanumeric)
        .take(48)
        .map(char::from)
        .collect();
    let api_key = format!("omi_{}", raw_token);

    // Hash the key for storage
    let mut hasher = Sha256::new();
    hasher.update(api_key.as_bytes());
    let key_hash = hex::encode(hasher.finalize());

    let row = queries::create_api_key(&state.db, auth.user_id, &key_hash, &req.name)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse { error: e.to_string() }),
            )
        })?;

    Ok(Json(CreateApiKeyResponse {
        key: row.into(),
        raw_token: api_key,
    }))
}

pub async fn list_api_keys(
    auth: AuthenticatedUser,
    State(state): State<AppState>,
) -> ApiResult<Vec<ApiKeyResponse>> {
    let keys = queries::find_api_keys_by_user(&state.db, auth.user_id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse { error: e.to_string() }),
            )
        })?;

    Ok(Json(keys.into_iter().map(|k| k.into()).collect()))
}

pub async fn delete_api_key(
    auth: AuthenticatedUser,
    State(state): State<AppState>,
    Path(key_id): Path<Uuid>,
) -> ApiResult<serde_json::Value> {
    let deleted = queries::delete_api_key(&state.db, key_id, auth.user_id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse { error: e.to_string() }),
            )
        })?;

    if deleted == 0 {
        return Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse { error: "API key not found".into() }),
        ));
    }

    Ok(Json(serde_json::json!({"deleted": true})))
}
