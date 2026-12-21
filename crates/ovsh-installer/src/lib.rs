use serde::{Deserialize, Serialize};
use std::net::IpAddr;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InstallerMode {
    Lab,
    Preview,
    Automated,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum InstallPhase {
    Preflight,
    ConfigValidation,
    InstallationPlan,
    UserConfirmation,
    DiskPreparation,
    FilesystemCreation,
    RootfsExtraction,
    KernelInstallation,
    InitramfsGeneration,
    PackageInstallation,
    BootloaderInstallation,
    NetworkConfiguration,
    SystemConfiguration,
    UserCreation,
    CertificateBootstrap,
    DatabaseBootstrap,
    ManagerConfiguration,
    AgentConfiguration,
    EngineConfiguration,
    OvcInstallation,
    OvshConfiguration,
    OpenrcConfiguration,
    DeploymentConfiguration,
    FinalValidation,
    InstallationCompleted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CheckStatus {
    Pass,
    Warning,
    Fail,
    NotAvailable,
    NotTested,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Check {
    pub name: String,
    pub status: CheckStatus,
    pub evidence: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DirectoryMode {
    Local,
    ActiveDirectory,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectoryConfig {
    pub mode: DirectoryMode,
    pub domain: Option<String>,
    pub domain_controller: Option<String>,
}

impl Default for DirectoryConfig {
    fn default() -> Self {
        Self {
            mode: DirectoryMode::Local,
            domain: None,
            domain_controller: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkConfig {
    pub hostname: String,
    pub fqdn: Option<String>,
    pub interface: Option<String>,
    pub address: Option<String>,
    pub prefix: Option<u8>,
    pub gateway: Option<String>,
    pub dns_primary: Option<String>,
    pub dns_secondary: Option<String>,
    pub vlan_id: Option<u16>,
    pub mtu: u16,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            hostname: "openvcp".into(),
            fqdn: None,
            interface: None,
            address: None,
            prefix: None,
            gateway: None,
            dns_primary: None,
            dns_secondary: None,
            vlan_id: None,
            mtu: 1500,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartitionSpec {
    pub name: String,
    pub size_mib: u64,
    pub filesystem: String,
    pub mountpoint: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageConfig {
    pub disk: Option<String>,
    pub disk_size_mib: Option<u64>,
    pub gpt: bool,
    pub efi_size_mib: u64,
    pub root_size_mib: Option<u64>,
    pub data_size_mib: Option<u64>,
    pub partitions: Vec<PartitionSpec>,
}

impl Default for StorageConfig {
    fn default() -> Self {
        Self {
            disk: None,
            disk_size_mib: None,
            gpt: true,
            efi_size_mib: 256,
            root_size_mib: None,
            data_size_mib: None,
            partitions: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallConfig {
    pub product: String,
    pub version: String,
    pub architecture: String,
    pub hostname: String,
    pub deployment_mode: String,
    pub node_role: String,
    pub management_cidr: Option<String>,
    pub system_disk: Option<String>,
    pub explicit_confirmation: bool,
    pub admin_username: String,
    pub network: NetworkConfig,
    pub directory: DirectoryConfig,
    pub storage: StorageConfig,
}

impl Default for InstallConfig {
    fn default() -> Self {
        Self {
            product: "OpenVCP OS".into(),
            version: "unknown".into(),
            architecture: std::env::consts::ARCH.into(),
            hostname: "openvcp".into(),
            deployment_mode: "standalone".into(),
            node_role: "control-plane+compute".into(),
            management_cidr: None,
            system_disk: None,
            explicit_confirmation: false,
            admin_username: "openvcp".into(),
            network: NetworkConfig::default(),
            directory: DirectoryConfig::default(),
            storage: StorageConfig::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallationPlan {
    pub mode: InstallerMode,
    pub phases: Vec<InstallPhase>,
    pub destructive: bool,
    pub warning: String,
    pub config: InstallConfig,
}

pub fn plan(config: InstallConfig, mode: InstallerMode) -> InstallationPlan {
    InstallationPlan {
        mode,
        phases: vec![
            InstallPhase::Preflight,
            InstallPhase::ConfigValidation,
            InstallPhase::InstallationPlan,
        ],
        destructive: false,
        warning: "LAB/PREVIEW: nenhum disco, bootloader ou serviço será alterado".into(),
        config,
    }
}

pub fn validate(config: &InstallConfig) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    if config.product.trim().is_empty() {
        errors.push("product não pode ser vazio".into());
    }
    if config.hostname.trim().is_empty() {
        errors.push("hostname não pode ser vazio".into());
    }
    if config.network.hostname != config.hostname {
        errors.push("hostname de rede e hostname do appliance devem ser iguais".into());
    }
    if config.admin_username != "openvcp" {
        errors.push("o usuário administrativo inicial deve ser openvcp".into());
    }
    if !["standalone", "create-cluster", "join-cluster", "recovery"]
        .contains(&config.deployment_mode.as_str())
    {
        errors.push("deployment_mode inválido".into());
    }
    if config.system_disk.is_some() && !config.explicit_confirmation {
        errors.push("disco selecionado exige confirmação explícita".into());
    }
    if let Some(prefix) = config.network.prefix {
        if prefix > 32 {
            errors.push("prefixo IPv4 deve estar entre 0 e 32".into());
        }
    } else if config.network.address.is_some() {
        errors.push("prefixo CIDR é obrigatório quando um endereço IP é informado".into());
    }
    for (name, value) in [
        ("address", &config.network.address),
        ("gateway", &config.network.gateway),
        ("dns_primary", &config.network.dns_primary),
        ("dns_secondary", &config.network.dns_secondary),
    ] {
        if let Some(value) = value {
            if value.parse::<IpAddr>().is_err() {
                errors.push(format!("{name} não é um endereço IP válido"));
            }
        }
    }
    if let Some(vlan) = config.network.vlan_id {
        if vlan == 0 || vlan > 4094 {
            errors.push("VLAN ID deve estar entre 1 e 4094".into());
        }
    }
    if config.network.mtu < 576 || config.network.mtu > 9216 {
        errors.push("MTU deve estar entre 576 e 9216".into());
    }
    match config.directory.mode {
        DirectoryMode::Local => {}
        DirectoryMode::ActiveDirectory => {
            if config
                .directory
                .domain
                .as_deref()
                .unwrap_or("")
                .trim()
                .is_empty()
            {
                errors.push("domínio é obrigatório no modo Active Directory".into());
            }
            if config
                .directory
                .domain_controller
                .as_deref()
                .unwrap_or("")
                .trim()
                .is_empty()
            {
                errors.push("domain controller é obrigatório no modo Active Directory".into());
            }
        }
    }
    if config.storage.disk.is_some() && !config.storage.gpt {
        errors.push("o layout inicial exige GPT".into());
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

pub fn validate_admin_password(password: &str, confirmation: &str) -> Result<(), String> {
    if password != confirmation {
        return Err("as senhas não coincidem".into());
    }
    if password.len() < 15 {
        return Err("a senha deve possuir pelo menos 15 bytes".into());
    }
    if password.len() > 72 {
        return Err("a senha deve possuir no máximo 72 bytes".into());
    }
    if password.chars().any(char::is_control) {
        return Err("a senha não pode conter caracteres de controle".into());
    }
    Ok(())
}

pub fn load_config(path: &Path) -> Result<InstallConfig, String> {
    let contents = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
    toml::from_str(&contents).map_err(|error| error.to_string())
}

pub fn render_network_config(config: &InstallConfig) -> Result<String, String> {
    validate(config).map_err(|errors| errors.join("; "))?;
    let network = &config.network;
    let interface = network.interface.as_deref().unwrap_or("eth0");
    let dns = [network.dns_primary.as_deref(), network.dns_secondary.as_deref()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(",");
    Ok(format!(
        "INTERFACE={}\nHOSTNAME={}\nADDRESS={}\nPREFIX={}\nGATEWAY={}\nDNS={}\n",
        interface,
        network.hostname,
        network.address.as_deref().unwrap_or(""),
        network.prefix.map(|value| value.to_string()).unwrap_or_default(),
        network.gateway.as_deref().unwrap_or(""),
        dns
    ))
}

pub fn hardware_preflight() -> Vec<Check> {
    vec![
        check_file(
            "architecture",
            Path::new("/proc/cpuinfo"),
            std::env::consts::ARCH.to_string(),
        ),
        check_file(
            "memory",
            Path::new("/proc/meminfo"),
            "meminfo observado".into(),
        ),
        check_dir("network", Path::new("/sys/class/net")),
        check_dir("storage", Path::new("/sys/block")),
        check_dir("firmware", Path::new("/sys/firmware")),
    ]
}

fn check_file(name: &str, path: &Path, evidence: String) -> Check {
    Check {
        name: name.into(),
        status: if path.exists() {
            CheckStatus::Pass
        } else {
            CheckStatus::NotAvailable
        },
        evidence: if path.exists() {
            evidence
        } else {
            format!("{} não disponível", path.display())
        },
    }
}
fn check_dir(name: &str, path: &Path) -> Check {
    check_file(name, path, format!("{} observado", path.display()))
}

pub fn render_plan(plan: &InstallationPlan) -> String {
    let mut out = format!("mode={:?}\nproduct={} version={} architecture={}\nhostname={} fqdn={} deployment_mode={} node_role={}\nnetwork={} prefix={:?} gateway={:?} dns_primary={:?} dns_secondary={:?}\ndirectory={:?} domain={:?} domain_controller={:?}\nstorage_disk={:?} disk_size_mib={:?} gpt={} efi_size_mib={}\n{}\nphases:\n", plan.mode, plan.config.product, plan.config.version, plan.config.architecture, plan.config.hostname, plan.config.network.fqdn.as_deref().unwrap_or("UNKNOWN"), plan.config.deployment_mode, plan.config.node_role, plan.config.network.address.as_deref().unwrap_or("DHCP"), plan.config.network.prefix, plan.config.network.gateway, plan.config.network.dns_primary, plan.config.network.dns_secondary, plan.config.directory.mode, plan.config.directory.domain, plan.config.directory.domain_controller, plan.config.storage.disk, plan.config.storage.disk_size_mib, plan.config.storage.gpt, plan.config.storage.efi_size_mib, plan.warning);
    for phase in &plan.phases {
        out.push_str(&format!("- {:?}\n", phase));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lab_plan_is_non_destructive() {
        let plan = plan(InstallConfig::default(), InstallerMode::Lab);
        assert!(!plan.destructive);
        assert!(plan.warning.contains("nenhum disco"));
    }
    #[test]
    fn disk_requires_confirmation() {
        let mut config = InstallConfig {
            system_disk: Some("/dev/test".into()),
            ..Default::default()
        };
        assert!(validate(&config).is_err());
        config.explicit_confirmation = true;
        assert!(validate(&config).is_ok());
    }

    #[test]
    fn password_policy_is_enforced() {
        assert!(validate_admin_password("short", "short").is_err());
        assert!(validate_admin_password("123456789012345", "123456789012345").is_ok());
        assert!(validate_admin_password("123456789012345", "different-password").is_err());
    }

    #[test]
    fn network_domain_and_storage_are_validated() {
        let mut config = InstallConfig::default();
        config.network.address = Some("10.124.10.20".into());
        config.network.prefix = Some(24);
        config.network.gateway = Some("10.124.10.1".into());
        config.network.dns_primary = Some("10.124.10.1".into());
        config.directory.mode = DirectoryMode::ActiveDirectory;
        config.directory.domain = Some("corp.example".into());
        config.directory.domain_controller = Some("10.124.10.10".into());
        config.storage.disk = Some("/dev/vda".into());
        config.explicit_confirmation = true;
        assert!(validate(&config).is_ok());
        config.directory.domain_controller = None;
        assert!(validate(&config).is_err());
    }

    #[test]
    fn network_config_is_rendered_for_openrc_boot() {
        let mut config = InstallConfig::default();
        config.network.interface = Some("enp1s0".into());
        config.network.address = Some("10.124.10.20".into());
        config.network.prefix = Some(24);
        config.network.gateway = Some("10.124.10.1".into());
        config.network.dns_primary = Some("10.124.10.1".into());
        assert_eq!(
            render_network_config(&config).unwrap(),
            "INTERFACE=enp1s0\nHOSTNAME=openvcp\nADDRESS=10.124.10.20\nPREFIX=24\nGATEWAY=10.124.10.1\nDNS=10.124.10.1\n"
        );
    }
}
