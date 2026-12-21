use serde::Deserialize;
use std::path::Path;
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Profile {
    pub id: String,
    pub appliance: String,
    #[serde(default)]
    pub allowed_commands: Vec<String>,
}
pub fn load_profile(path: &Path) -> Option<Profile> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|v| toml::from_str(&v).ok())
}
pub fn detect_profile() -> Profile {
    let path = Path::new("/etc/openvcp/ovsh/profile.toml");
    load_profile(path).unwrap_or(Profile {
        id: "unknown".into(),
        appliance: "unknown".into(),
        allowed_commands: vec![],
    })
}
