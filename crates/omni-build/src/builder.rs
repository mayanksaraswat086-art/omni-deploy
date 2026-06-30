use std::path::{Path, PathBuf};

use anyhow::Result;
use uuid::Uuid;

use crate::detector::{self, DetectedRuntime, DetectionResult};
use crate::rootfs::{build_rootfs_archive, RootfsConfig};
use crate::runtimes;

/// Result of a complete build operation
#[derive(Debug)]
pub struct BuildResult {
    pub build_id: Uuid,
    pub runtime: String,
    pub artifact_path: PathBuf,
    pub rootfs_path: PathBuf,
    pub output: String,
}

/// Options for a build operation
pub struct BuildOptions {
    pub build_id: Uuid,
    pub project_dir: PathBuf,
    pub output_dir: PathBuf,
    pub include_postgres: bool,
    pub include_redis: bool,
}

/// Run a full build cycle: detect → install deps → compile → create rootfs archive
pub async fn run_build(opts: &BuildOptions) -> Result<BuildResult> {
    let project_dir = &opts.project_dir;

    // Step 1: Detect project type
    tracing::info!("Detecting project type in: {}", project_dir.display());
    let detection = detector::detect(project_dir);

    if matches!(detection.runtime, DetectedRuntime::Generic) && !project_dir.join("Dockerfile").exists() {
        anyhow::bail!("Could not detect project type. Unsupported or missing project files.");
    }

    tracing::info!("Detected runtime: {}", detection.runtime.display_name());

    // Step 2: Install dependencies
    install_dependencies(project_dir, &detection).await?;

    // Step 3: Build the project
    compile_project(project_dir, &detection).await?;

    // Step 4: Find artifact
    let artifact = find_artifact(project_dir, &detection);

    // Step 5: Build rootfs archive
    let rootfs_filename = format!("{}-rootfs.tar.gz", opts.build_id);
    let rootfs_path = opts.output_dir.join(&rootfs_filename);

    let rootfs_config = RootfsConfig {
        runtime: detection.runtime.as_str().to_string(),
        include_postgres: opts.include_postgres,
        include_redis: opts.include_redis,
        artifact_path: artifact.clone(),
        run_script: generate_run_script(&detection),
    };

    build_rootfs_archive(&rootfs_config, &rootfs_path)
        .map_err(|e| anyhow::anyhow!("Rootfs build failed: {}", e))?;

    let output = format!("Build complete: {}", rootfs_path.display());
    Ok(BuildResult {
        build_id: opts.build_id,
        runtime: detection.runtime.as_str().to_string(),
        artifact_path: artifact.unwrap_or_else(|| project_dir.to_path_buf()),
        rootfs_path,
        output,
    })
}

async fn install_dependencies(dir: &Path, detection: &DetectionResult) -> Result<()> {
    match detection.runtime {
        DetectedRuntime::NodeJs => {
            runtimes::node::install_deps(dir).await?;
        }
        DetectedRuntime::Python => {
            runtimes::python::install_deps(dir).await?;
        }
        _ => {
            tracing::info!("No dependency installation for {}", detection.runtime.display_name());
        }
    }
    Ok(())
}

async fn compile_project(dir: &Path, detection: &DetectionResult) -> Result<()> {
    match detection.runtime {
        DetectedRuntime::NodeJs => {
            if detection.build_command.is_some() {
                runtimes::node::build(dir).await?;
            }
        }
        DetectedRuntime::Rust => {
            runtimes::rust::build(dir).await?;
        }
        DetectedRuntime::Go => {
            runtimes::go::build(dir).await?;
        }
        _ => {
            tracing::info!("No build step for {}", detection.runtime.display_name());
        }
    }
    Ok(())
}

fn find_artifact(dir: &Path, detection: &DetectionResult) -> Option<PathBuf> {
    match detection.runtime {
        DetectedRuntime::NodeJs => {
            for dir_name in &["dist", "build", "out", ".next"] {
                let candidate = dir.join(dir_name);
                if candidate.is_dir() {
                    return Some(candidate);
                }
            }
            Some(dir.to_path_buf())
        }
        DetectedRuntime::Rust => {
            let release = dir.join("target/release");
            if release.is_dir() {
                if let Ok(mut entries) = std::fs::read_dir(&release) {
                    while let Some(Ok(entry)) = entries.next() {
                        let path = entry.path();
                        if path.is_file() && path.extension().and_then(|e| e.to_str()) != Some("d") {
                            return Some(path);
                        }
                    }
                }
            }
            Some(dir.to_path_buf())
        }
        DetectedRuntime::Go => {
            let app = dir.join("app");
            if app.is_file() {
                return Some(app);
            }
            Some(dir.to_path_buf())
        }
        _ => Some(dir.to_path_buf()),
    }
}

fn generate_run_script(detection: &DetectionResult) -> String {
    match detection.runtime {
        DetectedRuntime::NodeJs => {
            let entry = detection.entrypoint.as_deref().unwrap_or("index.js");
            runtimes::node::generate_run_script(entry)
        }
        DetectedRuntime::Python => {
            let entry = detection.entrypoint.as_deref().unwrap_or("main");
            runtimes::python::generate_run_script(entry)
        }
        DetectedRuntime::Rust => {
            runtimes::rust::generate_run_script("app")
        }
        DetectedRuntime::Go => {
            runtimes::go::generate_run_script()
        }
        DetectedRuntime::Static => {
            runtimes::static_serve::generate_run_script()
        }
        _ => {
            r"#!/bin/sh
cd /app
exec /bin/sh
".to_string()
        }
    }
}
