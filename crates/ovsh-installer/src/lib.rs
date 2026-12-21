use serde::{Deserialize, Serialize};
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
    let mut out = format!("mode={:?}\nproduct={} version={} architecture={}\nhostname={} deployment_mode={} node_role={}\n{}\nphases:\n", plan.mode, plan.config.product, plan.config.version, plan.config.architecture, plan.config.hostname, plan.config.deployment_mode, plan.config.node_role, plan.warning);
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
}
