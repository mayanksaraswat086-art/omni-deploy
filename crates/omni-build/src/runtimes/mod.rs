use std::collections::HashMap;

pub mod go;
pub mod java;
pub mod node;
pub mod python;
pub mod ruby;
pub mod rust;
pub mod r#static;
pub mod static_serve;

#[derive(Debug, Clone)]
pub struct RuntimeConfig {
    pub name: String,
    pub base_image: String,
    pub packages: Vec<String>,
    pub env: HashMap<String, String>,
    pub s6_services: Vec<String>,
}

pub fn get_runtime_packages(runtime: &str) -> Vec<String> {
    match runtime {
        "node" => node::packages(),
        "python" => python::packages(),
        "rust" => rust::packages(),
        "go" => go::packages(),
        "static" => r#static::packages(),
        "ruby" => ruby::packages(),
        "java" => java::packages(),
        _ => vec![],
    }
}

pub fn get_s6_service_config(runtime: &str, run_command: Option<&str>) -> String {
    match runtime {
        "node" => node::s6_service(run_command),
        "python" => python::s6_service(run_command),
        "rust" => rust::s6_service(run_command),
        "go" => go::s6_service(run_command),
        "static" => r#static::s6_service(),
        "ruby" => ruby::s6_service(run_command),
        "java" => java::s6_service(run_command),
        _ => node::s6_service(run_command),
    }
}
