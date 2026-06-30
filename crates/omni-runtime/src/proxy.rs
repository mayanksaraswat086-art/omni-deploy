use std::net::SocketAddr;
use std::sync::Arc;

use hyper::body::Incoming;
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Request, Response};
use hyper_util::rt::TokioIo;
use sqlx::SqlitePool;
use tokio::net::TcpListener;
use uuid::Uuid;

use crate::vm_pool::VmPool;

const OMNI_DOMAIN_SUFFIX: &str = ".omni.app";
const VM_PORT: u16 = 8080;

fn extract_subdomain(host: &str) -> Option<String> {
    let host = host.trim().to_lowercase();
    let host = host.split(':').next().unwrap_or_default();
    if let Some(rest) = host.strip_suffix(OMNI_DOMAIN_SUFFIX) {
        let subdomain = rest.trim_end_matches('.');
        if !subdomain.is_empty() && !subdomain.contains('.') {
            return Some(subdomain.to_string());
        }
    }
    None
}

async fn find_project_id_by_subdomain(pool: &SqlitePool, subdomain: &str) -> Result<Uuid, String> {
    let row: Option<(String,)> = sqlx::query_as(
        "SELECT id FROM projects WHERE subdomain = $1",
    )
    .bind(subdomain)
    .fetch_optional(pool)
    .await
    .map_err(|e| format!("DB error: {}", e))?;

    let id_str = row.map(|r| r.0).ok_or_else(|| format!("Project not found for subdomain '{}'", subdomain))?;
    Uuid::parse_str(&id_str).map_err(|e| format!("Invalid UUID: {}", e))
}

async fn forward_to_vm(
    req: Request<Incoming>,
    target_host: &str,
    target_port: u16,
) -> Result<Response<String>, String> {
    use http_body_util::BodyExt;

    let addr = format!("{}:{}", target_host, target_port);
    let stream = tokio::net::TcpStream::connect(&addr)
        .await
        .map_err(|e| format!("Failed to connect to VM at {}: {}", addr, e))?;
    let io = TokioIo::new(stream);

    let (mut sender, conn) = hyper::client::conn::http1::handshake(io)
        .await
        .map_err(|e| format!("HTTP handshake with VM failed: {}", e))?;
    tokio::spawn(conn);

    let (head, body) = req.into_parts();
    let body_bytes = body.collect().await.map_err(|e| format!("Failed to read request body: {}", e))?.to_bytes();

    let mut forward_req_builder = hyper::Request::builder()
        .method(&head.method)
        .uri(&head.uri)
        .version(head.version);
    for (key, value) in &head.headers {
        if key != hyper::header::HOST {
            forward_req_builder = forward_req_builder.header(key, value);
        }
    }
    let forward_req = forward_req_builder
        .body(http_body_util::Full::new(body_bytes))
        .map_err(|e| format!("Failed to build forward request: {}", e))?;

    let resp = sender
        .send_request(forward_req)
        .await
        .map_err(|e| format!("Request to VM failed: {}", e))?;

    let (resp_head, resp_body) = resp.into_parts();
    let resp_body_bytes = resp_body
        .collect()
        .await
        .map_err(|e| format!("Failed to read VM response body: {}", e))?
        .to_bytes();

    let status = resp_head.status;
    let body_str = String::from_utf8_lossy(&resp_body_bytes).to_string();

    let mut builder = Response::builder().status(status);
    for (key, value) in resp_head.headers.iter() {
        builder = builder.header(key, value);
    }
    builder
        .body(body_str)
        .map_err(|e| format!("Failed to build response: {}", e))
}

#[derive(Clone)]
pub struct AppState {
    pub vm_pool: Arc<VmPool>,
    pub db: SqlitePool,
}

async fn handle_request(
    req: Request<Incoming>,
    state: AppState,
) -> Result<Response<String>, hyper::Error> {
    let host = req
        .headers()
        .get("host")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    let subdomain = match extract_subdomain(host) {
        Some(s) => s,
        None => {
            return Ok(Response::builder()
                .status(400)
                .body("Invalid host header — expected <project>.omni.app".to_string())
                .unwrap())
        }
    };

    let project_id = match find_project_id_by_subdomain(&state.db, &subdomain).await {
        Ok(id) => id,
        Err(msg) => {
            return Ok(Response::builder()
                .status(404)
                .body(format!("Not found: {}", msg))
                .unwrap())
        }
    };

    let vm = state.vm_pool.get_vm(&project_id).await;
    let handle = match vm {
        Some(h) => h,
        None => {
            return Ok(Response::builder()
                .status(503)
                .body("Service Unavailable: VM not running. Run `omni deploy` first.".to_string())
                .unwrap())
        }
    };

    state.vm_pool.mark_request(&project_id).await;

    match forward_to_vm(req, &handle.internal_ip, VM_PORT).await {
        Ok(resp) => Ok(resp),
        Err(msg) => Ok(Response::builder()
            .status(502)
            .body(format!("Bad Gateway: {}", msg))
            .unwrap()),
    }
}

pub async fn run_proxy(vm_pool: Arc<VmPool>, db: SqlitePool, addr: SocketAddr) -> color_eyre::eyre::Result<()> {
    let listener = TcpListener::bind(addr).await?;
    tracing::info!("Proxy listening on {}", addr);

    let state = AppState { vm_pool, db };

    loop {
        let (stream, peer) = listener.accept().await?;
        let state = state.clone();

        tokio::spawn(async move {
            let service = service_fn(move |req| handle_request(req, state.clone()));
            let io = TokioIo::new(stream);
            if let Err(e) = http1::Builder::new().serve_connection(io, service).await {
                tracing::warn!("Connection error from {}: {}", peer, e);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_subdomain_valid() {
        assert_eq!(
            extract_subdomain("my-project.omni.app"),
            Some("my-project".to_string())
        );
    }

    #[test]
    fn test_extract_subdomain_with_port() {
        assert_eq!(
            extract_subdomain("my-project.omni.app:8080"),
            Some("my-project".to_string())
        );
    }

    #[test]
    fn test_extract_subdomain_invalid() {
        assert_eq!(extract_subdomain("example.com"), None);
        assert_eq!(extract_subdomain(""), None);
    }

    #[test]
    fn test_extract_subdomain_nested() {
        assert_eq!(extract_subdomain("foo.bar.omni.app"), None);
    }
}
