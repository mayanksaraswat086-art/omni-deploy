use axum::{
    extract::{Multipart, Path, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::AuthenticatedUser;
use crate::db::{models::*, queries};
use crate::{AppState, ErrorResponse};

#[derive(Debug, Deserialize)]
pub struct CreateProjectRequest {
    pub name: String,
    pub language: String,
}

#[derive(Debug, Serialize)]
pub struct CreateProjectResponse {
    pub project: ProjectRow,
    pub url: String,
}

pub async fn list_projects(
    auth: AuthenticatedUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<ProjectRow>>, (StatusCode, Json<ErrorResponse>)> {
    let projects = queries::find_projects_by_user(&state.db, auth.user_id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse { error: e.to_string() }),
            )
        })?;
    Ok(Json(projects))
}

pub async fn create_project(
    auth: AuthenticatedUser,
    State(state): State<AppState>,
    Json(req): Json<CreateProjectRequest>,
) -> Result<Json<CreateProjectResponse>, (StatusCode, Json<ErrorResponse>)> {
    if req.name.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse { error: "Project name is required".into() }),
        ));
    }

    let subdomain = format!(
        "{}-{}",
        req.name.to_lowercase().replace(' ', "-"),
        Uuid::new_v4().to_string()[..8].to_string()
    );

    let project = queries::create_project(&state.db, auth.user_id, &req.name, &req.language, &subdomain)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse { error: e.to_string() }),
            )
        })?;

    Ok(Json(CreateProjectResponse {
        url: format!("https://{}.omni.app", project.subdomain),
        project,
    }))
}

pub async fn get_project(
    auth: AuthenticatedUser,
    State(state): State<AppState>,
    Path(project_id): Path<Uuid>,
) -> Result<Json<ProjectWithBuilds>, (StatusCode, Json<ErrorResponse>)> {
    let project = queries::find_project_by_id(&state.db, project_id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse { error: e.to_string() }),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(ErrorResponse { error: "Project not found".into() }),
            )
        })?;

    if project.user_id != auth.user_id {
        return Err((
            StatusCode::FORBIDDEN,
            Json(ErrorResponse { error: "Access denied".into() }),
        ));
    }

    let builds = queries::find_builds_by_project(&state.db, project_id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse { error: e.to_string() }),
            )
        })?;

    Ok(Json(ProjectWithBuilds {
        id: project.id,
        user_id: project.user_id,
        name: project.name,
        language: project.language,
        status: project.status,
        tier: project.tier,
        subdomain: project.subdomain,
        created_at: project.created_at,
        updated_at: project.updated_at,
        builds,
    }))
}

pub async fn delete_project(
    auth: AuthenticatedUser,
    State(state): State<AppState>,
    Path(project_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<ErrorResponse>)> {
    let project = queries::find_project_by_id(&state.db, project_id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse { error: e.to_string() }),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(ErrorResponse { error: "Project not found".into() }),
            )
        })?;

    if project.user_id != auth.user_id {
        return Err((
            StatusCode::FORBIDDEN,
            Json(ErrorResponse { error: "Access denied".into() }),
        ));
    }

    queries::delete_project(&state.db, project_id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse { error: e.to_string() }),
            )
        })?;

    Ok(Json(serde_json::json!({"deleted": true})))
}

pub async fn get_project_status(
    auth: AuthenticatedUser,
    State(state): State<AppState>,
    Path(project_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<ErrorResponse>)> {
    let project = queries::find_project_by_id(&state.db, project_id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse { error: e.to_string() }),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(ErrorResponse { error: "Project not found".into() }),
            )
        })?;

    if project.user_id != auth.user_id {
        return Err((
            StatusCode::FORBIDDEN,
            Json(ErrorResponse { error: "Access denied".into() }),
        ));
    }

    let builds = queries::find_builds_by_project(&state.db, project_id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse { error: e.to_string() }),
            )
        })?;

    Ok(Json(serde_json::json!({
        "id": project.id,
        "name": project.name,
        "status": project.status,
        "tier": project.tier,
        "subdomain": project.subdomain,
        "url": format!("https://{}.omni.app", project.subdomain),
        "builds": builds,
    })))
}

/// Extract an uploaded tarball into a temporary directory and return the path.
fn extract_tarball(data: &[u8]) -> Result<tempfile::TempDir, String> {
    let temp_dir = tempfile::tempdir().map_err(|e| format!("Failed to create temp dir: {}", e))?;

    let decoder = flate2::read::GzDecoder::new(data);
    let mut archive = tar::Archive::new(decoder);
    archive.set_overwrite(true);

    archive.unpack(temp_dir.path()).map_err(|e| format!("Failed to extract tarball: {}", e))?;

    // Find the actual source directory — if the tarball wraps everything in a single root dir, use that
    let entries: Vec<_> = std::fs::read_dir(temp_dir.path())
        .map_err(|e| format!("Failed to read temp dir: {}", e))?
        .filter_map(|e| e.ok())
        .collect();

    // If there's a single directory at the root, it's likely a wrapper dir
    let source = if entries.len() == 1 && entries[0].file_type().map(|t| t.is_dir()).unwrap_or(false) {
        entries[0].path()
    } else {
        temp_dir.path().to_path_buf()
    };

    // Write the source path into the temp dir so the caller can find it
    // (TempDir stays alive as long as the handle is held)
    let _ = std::fs::write(temp_dir.path().join(".omni-source-path"), source.to_string_lossy().as_bytes());

    Ok(temp_dir)
}

pub async fn deploy_project(
    auth: AuthenticatedUser,
    State(state): State<AppState>,
    Path(project_id): Path<Uuid>,
    mut multipart: Multipart,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<ErrorResponse>)> {
    // Verify project exists and belongs to user
    let project = queries::find_project_by_id(&state.db, project_id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse { error: e.to_string() }),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(ErrorResponse { error: "Project not found".into() }),
            )
        })?;

    if project.user_id != auth.user_id {
        return Err((
            StatusCode::FORBIDDEN,
            Json(ErrorResponse { error: "Access denied".into() }),
        ));
    }

    // Extract uploaded tarball from multipart form
    let mut tarball_data: Option<Vec<u8>> = None;
    while let Some(field) = multipart.next_field().await.map_err(|e| {
        (StatusCode::BAD_REQUEST, Json(ErrorResponse { error: format!("Invalid multipart data: {}", e) }))
    })? {
        if field.name() == Some("file") {
            tarball_data = Some(field.bytes().await.map_err(|e| {
                (StatusCode::BAD_REQUEST, Json(ErrorResponse { error: format!("Failed to read file: {}", e) }))
            })?.to_vec());
            break;
        }
    }

    let data = tarball_data.ok_or_else(|| {
        (StatusCode::BAD_REQUEST, Json(ErrorResponse { error: "Missing 'file' field in multipart upload".into() }))
    })?;

    // Extract tarball to temp directory
    let temp_dir = extract_tarball(&data).map_err(|e| {
        (StatusCode::BAD_REQUEST, Json(ErrorResponse { error: e }))
    })?;

    let source_path = temp_dir.path().join(".omni-source-path");
    let source = if source_path.exists() {
        std::fs::read_to_string(&source_path).unwrap_or_else(|_| temp_dir.path().to_string_lossy().to_string())
    } else {
        temp_dir.path().to_string_lossy().to_string()
    };

    // Update project status to deploying
    queries::update_project_status(&state.db, project_id, "deploying")
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse { error: e.to_string() }),
            )
        })?;

    // Create build record
    let build = queries::create_build(&state.db, project_id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse { error: e.to_string() }),
            )
        })?;

    // Run build in background — keep temp_dir alive via move
    let build_id = build.id;
    let project_id = project.id;
    let db = state.db.clone();

    tokio::spawn(async move {
        let _keep = temp_dir;

        if let Err(e) = run_build(&db, build_id, &source).await {
            tracing::error!("Build {} failed: {}", build_id, e);
            let _ = queries::update_build_status(
                &db, build_id, "failed", None, Some(&e.to_string()),
            ).await;
            let _ = queries::update_project_status(
                &db, project_id, "failed",
            ).await;
        }
    });

    Ok(Json(serde_json::json!({
        "build_id": build.id,
        "status": "queued",
        "message": "Build started. Use GET /api/projects/{id}/status to check progress.",
    })))
}

async fn run_build(
    db: &sqlx::SqlitePool,
    build_id: Uuid,
    source_path: &str,
) -> color_eyre::eyre::Result<()> {
    tracing::info!("Build {}: starting for {}", build_id, source_path);

    queries::update_build_status(db, build_id, "building", None, None).await?;

    // Detect language from source
    let detection = omni_build::detector::detect(std::path::Path::new(source_path));
    tracing::info!("Build {}: detected runtime: {:?}", build_id, detection.runtime);

    let run_script = omni_build::runtimes::get_s6_service_config(
        detection.runtime.as_str(),
        detection.run_command.as_deref(),
    );

    // Determine artifact path (source dir itself contains the code)
    let artifact = Some(std::path::PathBuf::from(source_path));

    // Build rootfs
    let config = omni_build::rootfs::RootfsConfig {
        runtime: detection.runtime.as_str().to_string(),
        include_postgres: false,
        include_redis: false,
        artifact_path: artifact,
        run_script,
    };

    let rootfs_path = format!("/tmp/omni-build-{}.tar.gz", build_id);
    omni_build::rootfs::build_rootfs_archive(
        &config,
        std::path::Path::new(&rootfs_path),
    )?;

    tracing::info!("Build {}: rootfs created at {}", build_id, rootfs_path);

    // Update build record
    queries::update_build_status(
        db,
        build_id,
        "succeeded",
        Some(&rootfs_path),
        None,
    ).await?;

    // Update project status
    let build = queries::find_build_by_id(db, build_id)
        .await?
        .ok_or_else(|| color_eyre::eyre::eyre!("Build not found after creation"))?;

    queries::update_project_status(db, build.project_id, "running").await?;

    tracing::info!("Build {}: completed successfully", build_id);
    Ok(())
}
