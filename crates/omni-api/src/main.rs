use std::net::SocketAddr;
use std::sync::Arc;

use axum::{
    routing::{delete, get, post},
    Router,
};
use sqlx::migrate::Migrator;
use sqlx::postgres::PgPoolOptions;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

use omni_api::config::ApiConfig;
use omni_api::{routes, AppState};

#[tokio::main]
async fn main() -> color_eyre::eyre::Result<()> {
    dotenvy::dotenv().ok();
    color_eyre::install()?;

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "omni_api=info,tower_http=info".into()))
        .init();

    let config = ApiConfig::from_env();
    let api_addr: SocketAddr = format!("{}:{}", &config.host, config.port).parse()?;

    let pool = PgPoolOptions::new()
        .max_connections(15)
        .connect(&config.database_url)
        .await
        .map_err(|e| {
            color_eyre::eyre::eyre!(
                "Failed to connect to PostgreSQL at {}\n\n  {}\n\n  Make sure PostgreSQL is running:\n  - Docker: docker run -d --name omni-pg -e POSTGRES_DB=omni_deploy -e POSTGRES_PASSWORD=postgres -p 5432:5432 postgres:16-alpine\n  - Windows: run `scripts/setup.ps1` to install PostgreSQL\n  - Or set DATABASE_URL to your existing PostgreSQL instance",
                config.database_url, e
            )
        })?;

    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let migrations_dir = manifest_dir.join("migrations");
    let migrator = Migrator::new(migrations_dir).await?;
    migrator.run(&pool).await?;

    tracing::info!("Database migrations applied successfully");

    // Spawn reverse proxy for subdomain → VM routing
    let proxy_addr: SocketAddr = ([0, 0, 0, 0], 8080).into();
    let vm_pool = Arc::new(omni_runtime::VmPool::new(
        "/var/lib/omni/jailer",
        "/var/lib/omni/vmlinux",
    ));
    let proxy_pool = vm_pool.clone();
    let proxy_db = pool.clone();
    tokio::spawn(async move {
        if let Err(e) = omni_runtime::proxy::run_proxy(proxy_pool, proxy_db, proxy_addr).await {
            tracing::error!("Reverse proxy exited: {}", e);
        }
    });
    tracing::info!("Reverse proxy started on http://{}", proxy_addr);

    let state = AppState {
        db: pool.clone(),
        config,
        _vm_pool: vm_pool,
    };

    let app = Router::new()
        .route("/health", get(health))
        .route("/api/auth/register", post(routes::auth::register))
        .route("/api/auth/login", post(routes::auth::login))
        .route("/api/auth/me", get(routes::auth::me))
        .route("/api/projects", get(routes::projects::list_projects).post(routes::projects::create_project))
        .route("/api/projects/{id}", get(routes::projects::get_project).delete(routes::projects::delete_project))
        .route("/api/projects/{id}/status", get(routes::projects::get_project_status))
        .route("/api/projects/{id}/deploy", post(routes::projects::deploy_project))
        .route("/api/api-keys", get(routes::api_keys::list_api_keys).post(routes::api_keys::create_api_key))
        .route("/api/api-keys/{id}", delete(routes::api_keys::delete_api_key))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(state);
    tracing::info!("Omni API server listening on http://{}", api_addr);

    let listener = tokio::net::TcpListener::bind(api_addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health() -> &'static str {
    "ok"
}
