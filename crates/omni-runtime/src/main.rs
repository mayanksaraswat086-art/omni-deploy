use std::net::SocketAddr;
use std::sync::Arc;

use sqlx::postgres::PgPoolOptions;
use tracing_subscriber::EnvFilter;

use omni_runtime::{proxy, scheduler, vm_pool::VmPool};

#[tokio::main]
async fn main() -> color_eyre::eyre::Result<()> {
    color_eyre::install()?;

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "omni_runtime=info".into()))
        .init();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/omni_deploy".to_string());
    let db = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    let chroot_base = std::env::var("FC_CHROOT_BASE").unwrap_or_else(|_| "/srv/jailer".to_string());
    let kernel_image = std::env::var("FC_KERNEL_IMAGE")
        .unwrap_or_else(|_| "/srv/kernel/vmlinux-5.10.bin".to_string());

    let pool = Arc::new(VmPool::new(&chroot_base, &kernel_image));

    let proxy_addr: SocketAddr = ([0, 0, 0, 0], 8080).into();

    tracing::info!("Omni Runtime starting...");
    tracing::info!("Proxy: http://{}", proxy_addr);
    tracing::info!("Chroot base: {}", chroot_base);
    tracing::info!("Kernel image: {}", kernel_image);

    let pool_for_reaper = pool.clone();
    tokio::spawn(async move {
        scheduler::start_scheduler(pool_for_reaper).await;
    });

    proxy::run_proxy(pool, db, proxy_addr).await?;

    Ok(())
}
