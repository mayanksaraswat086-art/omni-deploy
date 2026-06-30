#[cfg(unix)]
mod imp {
    use std::process::Command;

    use color_eyre::eyre::eyre;

    pub fn create_tap(tap_name: &str) -> color_eyre::eyre::Result<()> {
        let status = Command::new("ip")
            .args(["tuntap", "add", tap_name, "mode", "tap"])
            .status()
            .map_err(|e| eyre!("Failed to create TAP device: {}", e))?;

        if !status.success() {
            tracing::warn!("TAP device {} may already exist", tap_name);
        }

        let status = Command::new("ip")
            .args(["link", "set", tap_name, "up"])
            .status()
            .map_err(|e| eyre!("Failed to bring TAP device up: {}", e))?;

        if !status.success() {
            return Err(eyre!("Failed to bring TAP device up"));
        }

        tracing::info!("TAP device {} created and up", tap_name);
        Ok(())
    }

    pub fn setup_nat(tap_name: &str, vm_subnet: &str) -> color_eyre::eyre::Result<()> {
        let status = Command::new("iptables")
            .args(["-t", "nat", "-A", "POSTROUTING", "-s", vm_subnet, "-o", "eth0", "-j", "MASQUERADE"])
            .status()
            .map_err(|e| eyre!("Failed to set up iptables NAT: {}", e))?;

        if !status.success() {
            tracing::warn!("NAT rule may already exist");
        }

        let status = Command::new("iptables")
            .args(["-A", "FORWARD", "-i", tap_name, "-j", "ACCEPT"])
            .status()
            .map_err(|e| eyre!("Failed to set up FORWARD rule: {}", e))?;

        if !status.success() {
            tracing::warn!("FORWARD rule may already exist");
        }

        let status = Command::new("iptables")
            .args(["-A", "FORWARD", "-o", tap_name, "-j", "ACCEPT"])
            .status()
            .map_err(|e| eyre!("Failed to set up FORWARD rule: {}", e))?;

        if !status.success() {
            tracing::warn!("FORWARD rule may already exist");
        }

        tracing::info!("NAT rules set up for {} ({})", tap_name, vm_subnet);
        Ok(())
    }

    pub fn delete_tap(tap_name: &str) -> color_eyre::eyre::Result<()> {
        let status = Command::new("ip")
            .args(["link", "delete", tap_name])
            .status()
            .map_err(|e| eyre!("Failed to delete TAP device: {}", e))?;

        if !status.success() {
            tracing::warn!("Failed to delete TAP device {}", tap_name);
        }

        Ok(())
    }
}

#[cfg(not(unix))]
mod imp {
    pub fn create_tap(_tap_name: &str) -> color_eyre::eyre::Result<()> {
        Err(color_eyre::eyre::eyre!("Networking is only supported on Linux"))
    }
    pub fn setup_nat(_tap_name: &str, _vm_subnet: &str) -> color_eyre::eyre::Result<()> {
        Err(color_eyre::eyre::eyre!("Networking is only supported on Linux"))
    }
    pub fn delete_tap(_tap_name: &str) -> color_eyre::eyre::Result<()> {
        Err(color_eyre::eyre::eyre!("Networking is only supported on Linux"))
    }
}

pub fn generate_mac(index: u64) -> String {
    let b0 = (index >> 16) as u8;
    let b1 = (index >> 8) as u8;
    let b2 = index as u8;
    format!("02:00:00:{:02x}:{:02x}:{:02x}", b0, b1, b2)
}

pub fn tap_name_for(index: u64) -> String {
    format!("ftap{:04x}", index)
}

pub use imp::*;
