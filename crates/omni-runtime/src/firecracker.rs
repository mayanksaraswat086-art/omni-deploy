use serde::{Deserialize, Serialize};

use crate::vm_pool::VmConfig;

// ---------------------------------------------------------------------------
// Shared types (compiled on all platforms)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BootSource {
    pub kernel_image_path: String,
    pub boot_args: Option<String>,
    pub initrd_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Drive {
    pub drive_id: String,
    pub path_on_host: String,
    pub is_root_device: bool,
    pub is_read_only: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkInterface {
    pub iface_id: String,
    pub host_dev_name: String,
    pub guest_mac: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MachineConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vcpu_count: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mem_size_mib: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub smt: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VmInfo {
    pub state: VmState,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum VmState {
    NotStarted,
    Running,
    Paused,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionRequest {
    pub action_type: String,
}

#[derive(Debug)]
pub struct FirecrackerChild {
    pub vm_id: String,
}

// ---------------------------------------------------------------------------
// FirecrackerClient — cross-platform handle
// ---------------------------------------------------------------------------

pub struct FirecrackerClient;

#[cfg_attr(not(unix), allow(dead_code))]
impl FirecrackerClient {
    fn build_machine_config(config: &VmConfig) -> MachineConfig {
        MachineConfig {
            vcpu_count: Some(config.vcpu_count),
            mem_size_mib: Some(config.mem_size_mib),
            smt: None,
        }
    }

    fn build_boot_source(config: &VmConfig) -> BootSource {
        BootSource {
            kernel_image_path: config.kernel_path.clone(),
            boot_args: Some("console=ttyS0 reboot=k panic=1 pci=off".into()),
            initrd_path: None,
        }
    }

    fn build_drives(config: &VmConfig) -> Vec<Drive> {
        vec![Drive {
            drive_id: "rootfs".into(),
            path_on_host: config.rootfs_path.clone(),
            is_root_device: true,
            is_read_only: false,
        }]
    }

    fn build_network_interfaces(config: &VmConfig) -> Vec<NetworkInterface> {
        vec![NetworkInterface {
            iface_id: "eth0".into(),
            host_dev_name: config.tap_device.clone(),
            guest_mac: Some(config.guest_mac.clone()),
        }]
    }
}

// ---------------------------------------------------------------------------
// Unix: real Firecracker UDS API client — socket_path per operation
// ---------------------------------------------------------------------------

#[cfg(unix)]
mod imp {
    use hyper::body::Bytes;
    use hyper::{Method, Request};
    use hyper_util::rt::TokioIo;
    use tokio::net::UnixStream;
    use uuid::Uuid;

    use super::*;

    async fn fc_request(
        socket_path: &str,
        method: Method,
        path: &str,
        body: Option<Bytes>,
    ) -> color_eyre::eyre::Result<serde_json::Value> {
        let stream = UnixStream::connect(socket_path).await?;
        let io = TokioIo::new(stream);

        let (mut sender, conn) = hyper::client::conn::http1::handshake(io).await?;
        tokio::spawn(conn);

        let uri: hyper::Uri = format!("http://localhost{}", path).parse()?;
        let mut req_builder = Request::builder().method(&method).uri(uri);

        let req = if let Some(b) = body {
            req_builder = req_builder.header("Content-Type", "application/json");
            req_builder.body(hyper::body::Body::from(b))?
        } else {
            req_builder.body(hyper::body::Body::empty())?
        };

        let resp = sender.send_request(req).await?;
        let status = resp.status();
        let body_bytes = hyper::body::to_bytes(resp.into_body()).await?;

        if !status.is_success() {
            let text = String::from_utf8_lossy(&body_bytes);
            color_eyre::eyre::bail!("FC API error {}: {}", status, text);
        }

        if body_bytes.is_empty() {
            return Ok(serde_json::Value::Null);
        }
        Ok(serde_json::from_slice(&body_bytes)?)
    }

    impl FirecrackerClient {
        pub async fn configure_vm(config: &VmConfig, socket_path: &str) -> color_eyre::eyre::Result<String> {
            let vm_id = Uuid::new_v4().to_string();

            let mc = Self::build_machine_config(config);
            fc_request(socket_path, Method::PUT, "/machine-config", Some(serde_json::to_vec(&mc)?.into())).await?;

            let bs = Self::build_boot_source(config);
            fc_request(socket_path, Method::PUT, "/boot-source", Some(serde_json::to_vec(&bs)?.into())).await?;

            for drive in Self::build_drives(config) {
                fc_request(
                    socket_path,
                    Method::PUT,
                    &format!("/drives/{}", drive.drive_id),
                    Some(serde_json::to_vec(&drive)?.into()),
                ).await?;
            }

            for nic in Self::build_network_interfaces(config) {
                fc_request(
                    socket_path,
                    Method::PUT,
                    &format!("/network-interfaces/{}", nic.iface_id),
                    Some(serde_json::to_vec(&nic)?.into()),
                ).await?;
            }

            tracing::info!("VM {} configured via Firecracker API at {}", vm_id, socket_path);
            Ok(vm_id)
        }

        pub async fn start_vm(socket_path: &str) -> color_eyre::eyre::Result<()> {
            let body = serde_json::to_vec(&ActionRequest { action_type: "InstanceStart".into() })?;
            fc_request(socket_path, Method::PUT, "/actions", Some(body.into())).await?;
            tracing::info!("VM started at {}", socket_path);
            Ok(())
        }

        pub async fn stop_vm(socket_path: &str) -> color_eyre::eyre::Result<()> {
            let body = serde_json::to_vec(&ActionRequest { action_type: "SendCtrlAltDel".into() })?;
            match fc_request(socket_path, Method::PUT, "/actions", Some(body.into())).await {
                Ok(_) => tracing::info!("VM stop signal sent to {}", socket_path),
                Err(e) => tracing::warn!("Failed to send stop signal to {}: {}", socket_path, e),
            }
            Ok(())
        }

        pub async fn get_vm_state(socket_path: &str) -> color_eyre::eyre::Result<VmState> {
            match fc_request(socket_path, Method::GET, "/", None).await {
                Ok(val) => {
                    let info: VmInfo = serde_json::from_value(val)?;
                    Ok(info.state)
                }
                Err(_) => Ok(VmState::NotStarted),
            }
        }
    }

    impl FirecrackerChild {
        pub async fn spawn(vm_id: &str, chroot_base: &str, socket_path: &str) -> color_eyre::eyre::Result<Self> {
            use std::process::{Command, Stdio};

            let jailer_path = std::env::var("FC_JAILER").unwrap_or_else(|_| "/usr/bin/jailer".to_string());
            let fc_binary = std::env::var("FC_BINARY").unwrap_or_else(|_| "/usr/bin/firecracker".to_string());
            let chroot_dir = format!("{}/{}", chroot_base, vm_id);
            std::fs::create_dir_all(&chroot_dir)?;

            let _child = Command::new(&jailer_path)
                .args(["--id", vm_id, "--exec-file", &fc_binary, "--chroot-base-dir", chroot_base, "--", "--api-sock", socket_path])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| color_eyre::eyre::eyre!("Failed to spawn jailer: {}", e))?;

            tracing::info!("Jailer spawned for VM {} (socket: {})", vm_id, socket_path);
            Ok(FirecrackerChild { vm_id: vm_id.to_string() })
        }
    }
}

// ---------------------------------------------------------------------------
// Non-Unix: stubs
// ---------------------------------------------------------------------------

#[cfg(not(unix))]
mod imp {
    use super::*;

    impl FirecrackerClient {
        pub async fn configure_vm(_config: &VmConfig, _socket_path: &str) -> color_eyre::eyre::Result<String> {
            Err(color_eyre::eyre::eyre!("Firecracker is only supported on Linux"))
        }
        pub async fn start_vm(_socket_path: &str) -> color_eyre::eyre::Result<()> {
            Err(color_eyre::eyre::eyre!("Firecracker is only supported on Linux"))
        }
        pub async fn stop_vm(_socket_path: &str) -> color_eyre::eyre::Result<()> {
            Err(color_eyre::eyre::eyre!("Firecracker is only supported on Linux"))
        }
        pub async fn get_vm_state(_socket_path: &str) -> color_eyre::eyre::Result<VmState> {
            Err(color_eyre::eyre::eyre!("Firecracker is only supported on Linux"))
        }
    }

    impl FirecrackerChild {
        pub async fn spawn(_vm_id: &str, _chroot_base: &str, _socket_path: &str) -> color_eyre::eyre::Result<Self> {
            Err(color_eyre::eyre::eyre!("Firecracker is only supported on Linux"))
        }
    }
}
