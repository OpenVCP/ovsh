use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::net::IpAddr;
use std::path::Path;
use std::process::{Command, Stdio};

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
    pub locale: String,
    pub timezone: String,
    pub keyboard: String,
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
            locale: "pt-BR".into(),
            timezone: "America/Sao_Paulo".into(),
            keyboard: "br-abnt2".into(),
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstallDisk {
    pub path: String,
    pub size_bytes: u64,
    pub model: String,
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

pub fn discover_install_disks() -> Result<Vec<InstallDisk>, String> {
    let output = Command::new("lsblk")
        .args([
            "--bytes",
            "--noheadings",
            "--raw",
            "-o",
            "PATH,SIZE,TYPE,MODEL",
        ])
        .output()
        .map_err(|error| format!("lsblk indisponível: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    let mut disks = Vec::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let mut fields = line.split_whitespace();
        let Some(path) = fields.next() else { continue };
        let Some(size) = fields.next().and_then(|value| value.parse().ok()) else {
            continue;
        };
        let Some(kind) = fields.next() else { continue };
        if kind != "disk" || !path.starts_with("/dev/") {
            continue;
        }
        disks.push(InstallDisk {
            path: path.into(),
            size_bytes: size,
            model: fields.collect::<Vec<_>>().join(" "),
        });
    }
    Ok(disks)
}

fn run_checked(program: &str, args: &[&str]) -> Result<(), String> {
    let status = Command::new(program)
        .args(args)
        .status()
        .map_err(|error| format!("{program}: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "{program} terminou com código {}",
            status.code().unwrap_or(-1)
        ))
    }
}

fn command_available(program: &str) -> bool {
    Command::new("which")
        .arg(program)
        .status()
        .map(|status| status.success())
        .unwrap_or(false)
}

fn partition_disk(disk: &str) -> Result<(), String> {
    if command_available("sgdisk") {
        run_checked("sgdisk", &["--zap-all", disk])?;
        return run_checked(
            "sgdisk",
            &[
                "-n",
                "1:2048:+512M",
                "-t",
                "1:ef00",
                "-c",
                "1:OPENVCP-EFI",
                "-n",
                "2:0:0",
                "-t",
                "2:8300",
                "-c",
                "2:OPENVCPDATA",
                disk,
            ],
        );
    }
    let mut fdisk = Command::new("fdisk")
        .arg(disk)
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|error| format!("fdisk: {error}"))?;
    fdisk
        .stdin
        .take()
        .ok_or("stdin do fdisk indisponível")?
        .write_all(b"g\nn\n1\n\n+512M\nt\n1\nn\n2\n\n\nw\n")
        .map_err(|error| format!("fdisk: {error}"))?;
    if fdisk
        .wait()
        .map_err(|error| format!("fdisk: {error}"))?
        .success()
    {
        Ok(())
    } else {
        Err("fdisk não conseguiu criar a tabela GPT".into())
    }
}

fn partition_path(disk: &str, number: u8) -> String {
    if disk
        .chars()
        .last()
        .is_some_and(|value| value.is_ascii_digit())
    {
        format!("{disk}p{number}")
    } else {
        format!("{disk}{number}")
    }
}

fn resolve_artifact(name: &str) -> Result<std::path::PathBuf, String> {
    for path in [
        Path::new("/boot").join(name),
        Path::new("/installer-assets").join(name),
        Path::new("/usr/share/openvcp/install").join(name),
        Path::new("/media/openvcp").join(name),
    ] {
        if path.is_file() {
            return Ok(path);
        }
    }
    Err(format!("artefato de instalação não encontrado: {name}"))
}

fn verify_install_artifacts() -> Result<Vec<std::path::PathBuf>, String> {
    let names = [
        "vmlinuz-openvcp",
        "initramfs-openvcp",
        "openvcp-rootfs.tar.gz",
        "init-standalone",
    ];
    let mut paths = Vec::with_capacity(names.len());
    for name in names {
        let path = resolve_artifact(name)?;
        if fs::metadata(&path)
            .map_err(|error| format!("{name}: {error}"))?
            .len()
            == 0
        {
            return Err(format!("artefato vazio: {name}"));
        }
        paths.push(path);
    }
    if !command_available("tar")
        || !command_available("sgdisk")
        || !command_available("mkfs.vfat")
        || !command_available("mkfs.ext4")
        || !command_available("mount")
    {
        return Err("ferramentas de instalação incompletas no ambiente live".into());
    }
    Ok(paths)
}

fn extract_rootfs(archive: &Path, destination: &Path) -> Result<(), String> {
    let status = Command::new("tar")
        .args(["--numeric-owner", "-xpf"])
        .arg(archive)
        .args(["-C"])
        .arg(destination)
        .status()
        .map_err(|error| format!("tar rootfs: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("extração do rootfs oficial falhou".into())
    }
}

pub fn install_to_disk(config: &InstallConfig, password: &str) -> Result<(), String> {
    validate(config).map_err(|errors| errors.join("; "))?;
    let disk = config
        .storage
        .disk
        .as_deref()
        .ok_or("nenhum disco selecionado")?;
    if !config.explicit_confirmation {
        return Err("a confirmação explícita do disco é obrigatória".into());
    }
    if !disk.starts_with("/dev/") || disk.contains("/../") {
        return Err("disco alvo inválido".into());
    }
    let disks = discover_install_disks()?;
    let selected = disks
        .iter()
        .find(|candidate| candidate.path == disk)
        .ok_or("disco não foi identificado como dispositivo físico")?;
    if selected.size_bytes < 4 * 1024 * 1024 * 1024 {
        return Err("o disco precisa possuir pelo menos 4 GiB".into());
    }
    if password.is_empty() {
        return Err("senha administrativa ausente".into());
    }
    let artifacts = verify_install_artifacts()?;
    partition_disk(disk)?;
    run_checked("partprobe", &[disk])?;
    let efi = partition_path(disk, 1);
    let root_partition = partition_path(disk, 2);
    run_checked("mkfs.vfat", &["-F", "32", "-n", "OPENVCP-EFI", &efi])?;
    run_checked("mkfs.ext4", &["-F", "-L", "OPENVCPDATA", &root_partition])?;

    let mount_root = std::env::temp_dir().join(format!("openvcp-install-{}", std::process::id()));
    let mount_efi = mount_root.join("boot/efi");
    fs::create_dir_all(&mount_root).map_err(|error| error.to_string())?;
    run_checked(
        "mount",
        &[
            &root_partition,
            mount_root.to_str().ok_or("mountpoint inválido")?,
        ],
    )?;
    fs::create_dir_all(&mount_efi).map_err(|error| error.to_string())?;
    run_checked(
        "mount",
        &[&efi, mount_efi.to_str().ok_or("EFI mountpoint inválido")?],
    )?;
    let result = (|| {
        extract_rootfs(&artifacts[2], &mount_root)?;
        fs::create_dir_all(mount_root.join("boot/grub")).map_err(|error| error.to_string())?;
        fs::copy(&artifacts[0], mount_root.join("boot/vmlinuz-openvcp"))
            .map_err(|error| format!("kernel: {error}"))?;
        fs::copy(&artifacts[1], mount_root.join("boot/initramfs-openvcp"))
            .map_err(|error| format!("initramfs: {error}"))?;
        fs::copy(&artifacts[3], mount_root.join("init"))
            .map_err(|error| format!("init standalone: {error}"))?;
        let root_uuid = Command::new("blkid")
            .args(["-s", "UUID", "-o", "value", &root_partition])
            .output()
            .map_err(|error| format!("UUID da raiz: {error}"))?;
        let root_uuid = String::from_utf8_lossy(&root_uuid.stdout)
            .trim()
            .to_string();
        if root_uuid.is_empty() {
            return Err("não foi possível obter UUID da raiz".into());
        }
        fs::write(mount_root.join("etc/fstab"), "LABEL=OPENVCPDATA / ext4 defaults 0 1\nLABEL=OPENVCP-EFI /boot/efi vfat defaults 0 2\n").map_err(|error| error.to_string())?;
        fs::write(
            mount_root.join("etc/hostname"),
            format!("{}\n", config.hostname),
        )
        .map_err(|error| error.to_string())?;
        fs::create_dir_all(mount_root.join("etc/openvcp")).map_err(|error| error.to_string())?;
        fs::write(
            mount_root.join("etc/openvcp/network.conf"),
            render_network_config(config)?,
        )
        .map_err(|error| error.to_string())?;
        fs::write(
            mount_root.join("etc/openvcp/install-complete"),
            "OpenVCP OS persistent installation\n",
        )
        .map_err(|error| error.to_string())?;
        let grub_cfg = format!("search --no-floppy --fs-uuid --set=root {root_uuid}\nset default=0\nset timeout=3\nmenuentry 'OpenVCP OS' {{ linux /boot/vmlinuz-openvcp root=UUID={root_uuid} console=tty0 console=ttyS0,115200; initrd /boot/initramfs-openvcp }}\n");
        let cfg_path = mount_root.join("tmp/openvcp-grub.cfg");
        fs::write(&cfg_path, grub_cfg).map_err(|error| error.to_string())?;
        let efi_path = mount_root.join("boot/efi/EFI/BOOT/BOOTX64.EFI");
        fs::create_dir_all(efi_path.parent().ok_or("EFI path inválido")?)
            .map_err(|error| error.to_string())?;
        let efi_binary = mount_root.join("tmp/BOOTX64.EFI");
        if command_available("grub-mkstandalone") {
            let output = Command::new("grub-mkstandalone")
                .args([
                    "--modules=part_gpt fat linux normal",
                    "-O",
                    "x86_64-efi",
                    "--locales=",
                    "--fonts=",
                    "-o",
                ])
                .arg(&efi_binary)
                .arg(format!("boot/grub/grub.cfg={}", cfg_path.display()))
                .status()
                .map_err(|error| error.to_string())?;
            if !output.success() {
                return Err("grub-mkstandalone falhou".into());
            }
        } else if Path::new("/usr/share/openvcp/BOOTX64.EFI").is_file() {
            fs::copy("/usr/share/openvcp/BOOTX64.EFI", &efi_binary)
                .map_err(|error| format!("EFI prebuilt: {error}"))?;
        } else {
            return Err("grub-mkstandalone ou BOOTX64.EFI não disponível".into());
        }
        fs::copy(efi_binary, efi_path).map_err(|error| error.to_string())?;
        let mut chpasswd = Command::new("chroot")
            .args([
                mount_root.to_str().ok_or("rootfs inválido")?,
                "/usr/sbin/chpasswd",
            ])
            .stdin(Stdio::piped())
            .spawn()
            .map_err(|error| format!("chpasswd: {error}"))?;
        chpasswd
            .stdin
            .take()
            .ok_or("stdin do chpasswd indisponível")?
            .write_all(format!("openvcp:{password}\n").as_bytes())
            .map_err(|error| error.to_string())?;
        if !chpasswd
            .wait()
            .map_err(|error| error.to_string())?
            .success()
        {
            return Err("chpasswd falhou".into());
        }
        Ok(())
    })();
    let _ = run_checked("sync", &[]);
    let _ = run_checked("umount", &[mount_efi.to_str().unwrap_or("")]);
    let _ = run_checked("umount", &[mount_root.to_str().unwrap_or("")]);
    let _ = fs::remove_dir_all(&mount_root);
    result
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
    let dns = [
        network.dns_primary.as_deref(),
        network.dns_secondary.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(",");
    Ok(format!(
        "INTERFACE={}\nHOSTNAME={}\nADDRESS={}\nPREFIX={}\nGATEWAY={}\nDNS={}\n",
        interface,
        network.hostname,
        network.address.as_deref().unwrap_or(""),
        network
            .prefix
            .map(|value| value.to_string())
            .unwrap_or_default(),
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
