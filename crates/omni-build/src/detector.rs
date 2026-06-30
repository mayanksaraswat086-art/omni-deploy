use std::collections::HashSet;
use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub enum DetectedRuntime {
    NodeJs,
    Python,
    Rust,
    Go,
    Static,
    Ruby,
    Java,
    Generic,
}

impl DetectedRuntime {
    pub fn as_str(&self) -> &'static str {
        match self {
            DetectedRuntime::NodeJs => "node",
            DetectedRuntime::Python => "python",
            DetectedRuntime::Rust => "rust",
            DetectedRuntime::Go => "go",
            DetectedRuntime::Static => "static",
            DetectedRuntime::Ruby => "ruby",
            DetectedRuntime::Java => "java",
            DetectedRuntime::Generic => "generic",
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            DetectedRuntime::NodeJs => "Node.js",
            DetectedRuntime::Python => "Python",
            DetectedRuntime::Rust => "Rust",
            DetectedRuntime::Go => "Go",
            DetectedRuntime::Static => "Static Site",
            DetectedRuntime::Ruby => "Ruby",
            DetectedRuntime::Java => "Java",
            DetectedRuntime::Generic => "Generic",
        }
    }
}

#[derive(Debug, Clone)]
pub struct DetectionResult {
    pub runtime: DetectedRuntime,
    pub version: Option<String>,
    pub build_command: Option<String>,
    pub run_command: Option<String>,
    pub entrypoint: Option<String>,
    pub env: Vec<(String, String)>,
}

pub fn detect(project_dir: &Path) -> DetectionResult {
    let files = list_files(project_dir);

    if cfg!(test) {
        tracing::debug!("Files in {:?}: {:?}", project_dir, files);
    }

    if has_file(&files, "Cargo.toml") {
        detect_rust()
    } else if has_file(&files, "package.json") {
        detect_node(&files)
    } else if has_any_file(&files, &["pyproject.toml", "requirements.txt", "setup.py", "Pipfile"]) {
        detect_python(&files)
    } else if has_file(&files, "go.mod") {
        detect_go()
    } else if has_file(&files, "Gemfile") {
        detect_ruby()
    } else if has_any_file(&files, &["pom.xml", "build.gradle", "build.gradle.kts"]) {
        detect_java()
    } else if has_any_file(&files, &["index.html", "index.htm"]) {
        detect_static()
    } else {
        DetectionResult {
            runtime: DetectedRuntime::Generic,
            version: None,
            build_command: None,
            run_command: None,
            entrypoint: None,
            env: vec![],
        }
    }
}

fn list_files(dir: &Path) -> HashSet<String> {
    let mut files = HashSet::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            if let Some(name) = entry.file_name().to_str() {
                files.insert(name.to_string());
            }
        }
    }
    files
}

fn has_file(files: &HashSet<String>, name: &str) -> bool {
    files.iter().any(|f| f.eq_ignore_ascii_case(name))
}

fn has_any_file(files: &HashSet<String>, names: &[&str]) -> bool {
    names.iter().any(|n| files.iter().any(|f| f.eq_ignore_ascii_case(n)))
}

fn detect_node(files: &HashSet<String>) -> DetectionResult {
    let _has_yarn = has_file(files, "yarn.lock");
    let _has_pnpm = has_file(files, "pnpm-lock.yaml");

    let build;
    let run;

    if has_file(files, "next.config.js") || has_file(files, "next.config.ts") {
        build = Some("npm run build".into());
        run = Some("npm start".into());
    } else if has_file(files, "vite.config.ts") || has_file(files, "vite.config.js") {
        build = Some("npm run build".into());
        run = Some("npm run preview".into());
    } else {
        build = Some("npm install".into());
        run = Some("npm start".into());
    }

    let entry = if has_file(files, "server.js") || has_file(files, "app.js") || has_file(files, "index.js") {
        Some("index.js".into())
    } else {
        None
    };

    DetectionResult {
        runtime: DetectedRuntime::NodeJs,
        version: Some("22".into()),
        build_command: build,
        run_command: run,
        entrypoint: entry,
        env: vec![("NODE_ENV".into(), "production".into())],
    }
}

fn detect_python(_files: &HashSet<String>) -> DetectionResult {
    DetectionResult {
        runtime: DetectedRuntime::Python,
        version: Some("3.12".into()),
        build_command: Some("pip install -r requirements.txt".into()),
        run_command: None,
        entrypoint: None,
        env: vec![("PYTHONUNBUFFERED".into(), "1".into())],
    }
}

fn detect_rust() -> DetectionResult {
    DetectionResult {
        runtime: DetectedRuntime::Rust,
        version: Some("1.80".into()),
        build_command: Some("cargo build --release".into()),
        run_command: Some("./target/release/app".into()),
        entrypoint: None,
        env: vec![("RUST_LOG".into(), "info".into())],
    }
}

fn detect_go() -> DetectionResult {
    DetectionResult {
        runtime: DetectedRuntime::Go,
        version: Some("1.22".into()),
        build_command: Some("go build -o app".into()),
        run_command: Some("./app".into()),
        entrypoint: None,
        env: vec![],
    }
}

fn detect_ruby() -> DetectionResult {
    DetectionResult {
        runtime: DetectedRuntime::Ruby,
        version: Some("3.3".into()),
        build_command: Some("bundle install".into()),
        run_command: Some("bundle exec rackup -p 8080".into()),
        entrypoint: None,
        env: vec![("RACK_ENV".into(), "production".into())],
    }
}

fn detect_java() -> DetectionResult {
    DetectionResult {
        runtime: DetectedRuntime::Java,
        version: Some("21".into()),
        build_command: Some("./mvnw package -DskipTests".into()),
        run_command: Some("java -jar target/*.jar".into()),
        entrypoint: None,
        env: vec![],
    }
}

fn detect_static() -> DetectionResult {
    DetectionResult {
        runtime: DetectedRuntime::Static,
        version: None,
        build_command: None,
        run_command: None,
        entrypoint: None,
        env: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_detect_node() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("package.json"), "{}").unwrap();
        let result = detect(dir.path());
        assert_eq!(result.runtime, DetectedRuntime::NodeJs);
    }

    #[test]
    fn test_detect_rust() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("Cargo.toml"), "[package]\nname = \"test\"\n").unwrap();
        let result = detect(dir.path());
        assert_eq!(result.runtime, DetectedRuntime::Rust);
    }

    #[test]
    fn test_detect_python() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("requirements.txt"), "flask\n").unwrap();
        let result = detect(dir.path());
        assert_eq!(result.runtime, DetectedRuntime::Python);
    }

    #[test]
    fn test_detect_static() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("index.html"), "<html></html>").unwrap();
        let result = detect(dir.path());
        assert_eq!(result.runtime, DetectedRuntime::Static);
    }

    #[test]
    fn test_detect_unknown_is_generic() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("random.txt"), "hello").unwrap();
        let result = detect(dir.path());
        assert_eq!(result.runtime, DetectedRuntime::Generic);
    }
}
