use std::path::{Path, PathBuf};

use color_eyre::eyre::Result;
use flate2::write::GzEncoder;
use flate2::Compression;
use tar::Builder;

/// Configuration for building a rootfs image archive.
pub struct RootfsConfig {
    pub runtime: String,
    pub include_postgres: bool,
    pub include_redis: bool,
    pub artifact_path: Option<PathBuf>,
    pub run_script: String,
}

/// Build a compressed rootfs archive (tar.gz) at the given output path.
pub fn build_rootfs_archive(config: &RootfsConfig, output_path: &Path) -> Result<()> {
    let file = std::fs::File::create(output_path)?;
    let encoder = GzEncoder::new(file, Compression::best());
    let mut archive = Builder::new(encoder);

    // 1. Basic filesystem skeleton
    for dir in &[
        "dev", "proc", "sys", "tmp", "etc", "etc/s6", "etc/s6/cont-init.d",
        "etc/services", "app", "var", "var/lib", "var/log",
        "usr", "usr/bin", "usr/lib", "usr/local", "usr/local/bin",
    ] {
        let path = PathBuf::from(dir);
        archive.append_dir(path, ".")?;
    }

    // 2. s6-overlay run script
    append_script(&mut archive, "etc/services/run", &config.run_script)?;

    // 3. Setup script (install runtime + databases)
    let setup_script = generate_setup_script(config);
    append_script(&mut archive, "etc/s6/cont-init.d/01-setup", &setup_script)?;

    // 4. Copy project artifact into /app
    if let Some(ref artifact) = config.artifact_path {
        if artifact.exists() && artifact.is_file() {
            let dest = PathBuf::from("app").join(
                artifact.file_name().unwrap_or(std::ffi::OsStr::new("app")),
            );
            let mut header = tar::Header::new_gnu();
            let metadata = std::fs::metadata(artifact)?;
            header.set_entry_type(tar::EntryType::Regular);
            header.set_size(metadata.len());
            header.set_mode(0o755);
            header.set_mtime(0);
            header.set_cksum();
            archive.append_data(&mut header, &dest, std::fs::File::open(artifact)?)?;
        } else if artifact.exists() && artifact.is_dir() {
            archive.append_dir_all("app", artifact)?;
        }
    }

    let encoder = archive.into_inner()?;
    encoder.finish()?;

    tracing::info!("Rootfs archive built: {:?} ({})", output_path, human_size(output_path));
    Ok(())
}

fn append_script(
    archive: &mut Builder<GzEncoder<std::fs::File>>,
    path: &str,
    content: &str,
) -> Result<()> {
    let mut header = tar::Header::new_gnu();
    let bytes = content.as_bytes();
    header.set_entry_type(tar::EntryType::Regular);
    header.set_size(bytes.len() as u64);
    header.set_mode(0o755);
    header.set_mtime(0);
    header.set_cksum();
    archive.append_data(&mut header, Path::new(path), bytes)?;
    Ok(())
}

fn generate_setup_script(config: &RootfsConfig) -> String {
    let mut script = String::from(
        "#!/bin/sh\nset -e\necho 'Omni: setting up runtime...'\n",
    );

    match config.runtime.as_str() {
        "node" => script.push_str("apk add --no-cache nodejs npm\n"),
        "python" => script.push_str("apk add --no-cache python3 py3-pip\n"),
        "rust" => script.push_str("apk add --no-cache libgcc\n"),
        "go" => script.push_str("apk add --no-cache go\n"),
        "static" => script.push_str("apk add --no-cache python3\n"),
        _ => {}
    }

    if config.include_postgres {
        script.push_str(
            "apk add --no-cache postgresql16\n\
             mkdir -p /var/lib/postgresql/data\n\
             chown postgres:postgres /var/lib/postgresql/data\n\
             su postgres -c 'initdb -D /var/lib/postgresql/data'\n",
        );
    }

    if config.include_redis {
        script.push_str("apk add --no-cache redis\n");
    }

    script
}

fn human_size(path: &Path) -> String {
    if let Ok(meta) = std::fs::metadata(path) {
        let len = meta.len();
        if len > 1_000_000 {
            format!("{:.1} MB", len as f64 / 1_000_000.0)
        } else if len > 1_000 {
            format!("{:.1} KB", len as f64 / 1_000.0)
        } else {
            format!("{} B", len)
        }
    } else {
        "unknown".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_build_rootfs_archive() {
        let dir = TempDir::new().unwrap();
        let output = dir.path().join("rootfs.tar.gz");

        let config = RootfsConfig {
            runtime: "node".into(),
            include_postgres: false,
            include_redis: false,
            artifact_path: None,
            run_script: "#!/bin/sh\ncd /app\nexec node index.js\n".into(),
        };

        build_rootfs_archive(&config, &output).unwrap();
        assert!(output.exists());
        assert!(std::fs::metadata(&output).unwrap().len() > 100);
    }

    #[test]
    fn test_build_rootfs_with_artifact() {
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join("app.bin"), "fake-binary-content").unwrap();
        let output = dir.path().join("rootfs.tar.gz");

        let config = RootfsConfig {
            runtime: "rust".into(),
            include_postgres: true,
            include_redis: true,
            artifact_path: Some(dir.path().join("app.bin")),
            run_script: "#!/bin/sh\ncd /app\nexec ./app.bin\n".into(),
        };

        build_rootfs_archive(&config, &output).unwrap();
        assert!(output.exists());
    }
}
