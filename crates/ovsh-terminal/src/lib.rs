#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemIdentity {
    pub hostname: String,
    pub kernel: String,
    pub cluster: String,
    pub role: String,
    pub mode: String,
    pub network: String,
}

fn read_value(path: &str) -> String {
    std::fs::read_to_string(path)
        .map(|value| value.trim().to_string())
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "UNKNOWN".into())
}

pub fn identity(profile: &str, mode: &str) -> SystemIdentity {
    let hostname = read_value("/etc/hostname");
    let role = read_value("/etc/openvcp/role");
    let cluster = read_value("/etc/openvcp/cluster");
    let network = read_value("/etc/openvcp/network");
    SystemIdentity {
        hostname: if hostname == "UNKNOWN" {
            hostname
        } else {
            hostname.to_ascii_uppercase()
        },
        kernel: read_value("/proc/sys/kernel/osrelease"),
        cluster,
        role: if role == "UNKNOWN" {
            match profile.to_ascii_lowercase().as_str() {
                "openvcp" | "compute" => "COMPUTE".into(),
                "openvnp" | "network" => "NETWORK".into(),
                "openccp" | "cloud" => "CLOUD".into(),
                "opendpp" | "backup" => "BACKUP".into(),
                _ => profile.to_ascii_uppercase(),
            }
        } else {
            role
        },
        mode: mode.into(),
        network,
    }
}

pub fn welcome(identity: &SystemIdentity, color: bool) -> String {
    let plain = format!("OVSH | {}\nOpenVCP OS\nOpen Virtual Shell | OVSH\nHostname : {}\nKernel   : {}\nShell    : OVSH\nCluster  : {}\nRole     : {}\nMode     : {}\nNetwork  : {}\n\n", identity.hostname, identity.hostname, identity.kernel, identity.cluster, identity.role, identity.mode, identity.network);
    if color && std::env::var_os("NO_COLOR").is_none() {
        format!("\x1b[38;5;141m{plain}\x1b[0m")
    } else {
        plain
    }
}

pub fn prompt(user: &str, identity: &SystemIdentity, color: bool) -> String {
    let glyph = if std::env::var_os("OVSH_ASCII").is_some() {
        ">"
    } else {
        "❯"
    };
    let role = role_label(&identity.role);
    let plain = format!("{user}@{}[{role}] {glyph} ", identity.hostname);
    if color && std::env::var_os("NO_COLOR").is_none() {
        format!("\x1b[38;5;141m{plain}\x1b[0m")
    } else {
        plain
    }
}

fn role_label(role: &str) -> String {
    let normalized = role.to_ascii_lowercase();
    if normalized.contains("compute") {
        "COMPUTE".into()
    } else if normalized.contains("network") {
        "NETWORK".into()
    } else if normalized.contains("cloud") {
        "CLOUD".into()
    } else if normalized.contains("backup") {
        "BACKUP".into()
    } else if normalized.contains("observability") {
        "OBSERVABILITY".into()
    } else {
        role.to_ascii_uppercase()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_compute_prompt() {
        let identity = SystemIdentity {
            hostname: "OPENVCP-01".into(),
            kernel: "6.18.68-openvcp".into(),
            cluster: "OPENVCP-DC01".into(),
            role: "Control Plane + Compute".into(),
            mode: "OPERATIONAL".into(),
            network: "10.124.10.0/24".into(),
        };
        assert_eq!(
            prompt("openvcp", &identity, false),
            "openvcp@OPENVCP-01[COMPUTE] ❯ "
        );
    }

    #[test]
    fn global_appliance_prompts_are_stable() {
        for (hostname, role, expected) in [
            ("OPENVCP-01", "compute", "openvcp@OPENVCP-01[COMPUTE] ❯ "),
            ("OPENVNP-01", "network", "openvcp@OPENVNP-01[NETWORK] ❯ "),
            ("OPENCCP-01", "cloud", "openvcp@OPENCCP-01[CLOUD] ❯ "),
            ("OPENDPP-01", "backup", "openvcp@OPENDPP-01[BACKUP] ❯ "),
            (
                "OBS-01",
                "observability",
                "openvcp@OBS-01[OBSERVABILITY] ❯ ",
            ),
        ] {
            let identity = SystemIdentity {
                hostname: hostname.into(),
                kernel: "test".into(),
                cluster: "UNKNOWN".into(),
                role: role.into(),
                mode: "OPERATIONAL".into(),
                network: "UNKNOWN".into(),
            };
            assert_eq!(prompt("openvcp", &identity, false), expected);
        }
    }
}
