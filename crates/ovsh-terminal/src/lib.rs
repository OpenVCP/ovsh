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
            profile.to_ascii_uppercase()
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
    let plain = format!(
        "{user}@{}\n[{}]\n\n{glyph} ",
        identity.hostname, identity.role
    );
    if color && std::env::var_os("NO_COLOR").is_none() {
        format!("\x1b[38;5;141m{plain}\x1b[0m")
    } else {
        plain
    }
}
