use std::collections::HashMap;
use std::time::{Duration, Instant};

use tokio::sync::Mutex;
use uuid::Uuid;

use crate::firecracker::{FirecrackerChild, FirecrackerClient};
use crate::networking;
use omni_common::types::Tier;

#[derive(Debug, Clone)]
pub struct VmConfig {
    pub project_id: Uuid,
    pub subdomain: String,
    pub rootfs_path: String,
    pub kernel_path: String,
    pub mem_size_mib: u64,
    pub vcpu_count: u8,
    pub tap_device: String,
    pub guest_mac: String,
    pub tier: Tier,
}

#[derive(Debug, Clone)]
pub struct VmHandle {
    pub id: String,
    pub config: VmConfig,
    pub started_at: Option<Instant>,
    pub last_request_at: Instant,
    pub internal_ip: String,
    pub socket_path: String,
}

pub struct VmPool {
    vms: Mutex<HashMap<Uuid, VmHandle>>,
    chroot_base: String,
    kernel_path: String,
    next_tap_index: Mutex<u64>,
}

impl VmPool {
    pub fn new(chroot_base: &str, kernel_path: &str) -> Self {
        VmPool {
            vms: Mutex::new(HashMap::new()),
            chroot_base: chroot_base.to_string(),
            kernel_path: kernel_path.to_string(),
            next_tap_index: Mutex::new(1),
        }
    }

    pub async fn create_vm(
        &self,
        project_id: Uuid,
        subdomain: &str,
        rootfs_path: &str,
        tier: Tier,
    ) -> color_eyre::eyre::Result<VmHandle> {
        let vm_id = Uuid::new_v4().to_string();
        let mut idx = self.next_tap_index.lock().await;
        let tap_name = networking::tap_name_for(*idx);
        let guest_mac = networking::generate_mac(*idx);
        *idx += 1;

        networking::create_tap(&tap_name)?;
        networking::setup_nat(&tap_name, "172.16.0.0/24")?;

        let config = VmConfig {
            project_id,
            subdomain: subdomain.to_string(),
            rootfs_path: rootfs_path.to_string(),
            kernel_path: self.kernel_path.clone(),
            mem_size_mib: tier.mem_size_mib(),
            vcpu_count: tier.vcpu_count(),
            tap_device: tap_name,
            guest_mac,
            tier,
        };

        let socket_path = format!("/tmp/firecracker/{}/firecracker.socket", vm_id);
        let child = FirecrackerChild::spawn(&vm_id, &self.chroot_base, &socket_path).await?;

        tokio::time::sleep(Duration::from_millis(500)).await;

        FirecrackerClient::configure_vm(&config, &socket_path).await?;
        FirecrackerClient::start_vm(&socket_path).await?;

        let handle = VmHandle {
            id: child.vm_id.clone(),
            config,
            started_at: Some(Instant::now()),
            last_request_at: Instant::now(),
            internal_ip: "172.16.0.2".to_string(),
            socket_path,
        };

        let mut vms = self.vms.lock().await;
        vms.insert(project_id, handle.clone());

        tracing::info!(vm_id = %child.vm_id, project_id = %project_id, "VM created");
        Ok(handle)
    }

    pub async fn get_vm(&self, project_id: &Uuid) -> Option<VmHandle> {
        self.vms.lock().await.get(project_id).cloned()
    }

    pub async fn stop_vm(&self, project_id: &Uuid) -> color_eyre::eyre::Result<()> {
        let mut vms = self.vms.lock().await;
        if let Some(handle) = vms.remove(project_id) {
            FirecrackerClient::stop_vm(&handle.socket_path).await?;
            networking::delete_tap(&handle.config.tap_device)?;
            tracing::info!(vm_id = %handle.id, project_id = %project_id, "VM stopped");
        }
        Ok(())
    }

    pub async fn mark_request(&self, project_id: &Uuid) {
        if let Some(handle) = self.vms.lock().await.get_mut(project_id) {
            handle.last_request_at = Instant::now();
        }
    }

    pub async fn idle_vms(&self, max_idle: Duration) -> Vec<Uuid> {
        let now = Instant::now();
        self.vms
            .lock()
            .await
            .iter()
            .filter(|(_, h)| now.duration_since(h.last_request_at) > max_idle)
            .map(|(id, _)| *id)
            .collect()
    }

    pub async fn vm_count(&self) -> usize {
        self.vms.lock().await.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_empty_pool() {
        let pool = VmPool::new("/tmp/jailer", "/boot/vmlinux");
        assert_eq!(pool.vm_count().await, 0);
        assert!(pool.idle_vms(Duration::from_secs(1)).await.is_empty());
    }

    #[tokio::test]
    async fn test_mark_request_updates_timestamp() {
        let pool = VmPool::new("/tmp/jailer", "/boot/vmlinux");
        pool.mark_request(&Uuid::new_v4()).await;
    }

    #[test]
    fn test_generate_mac() {
        let mac = networking::generate_mac(1);
        assert!(mac.starts_with("02:00:00:"));
        assert_eq!(mac.len(), 17);
    }

    #[test]
    fn test_tap_name_for() {
        let name = networking::tap_name_for(42);
        assert_eq!(name, "ftap002a");
    }

    #[test]
    fn test_tier_mem_size() {
        assert_eq!(Tier::Free.mem_size_mib(), 256);
        assert_eq!(Tier::Paid.mem_size_mib(), 1024);
    }

    #[test]
    fn test_tier_vcpu_count() {
        assert_eq!(Tier::Free.vcpu_count(), 1);
        assert_eq!(Tier::Paid.vcpu_count(), 2);
    }

    #[test]
    fn test_tier_idle_duration() {
        assert_eq!(Tier::Free.max_idle_duration(), Duration::from_secs(1200));
        assert_eq!(Tier::Paid.max_idle_duration(), Duration::MAX);
    }
}
