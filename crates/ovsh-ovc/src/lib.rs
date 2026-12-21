use std::process::{Command, Stdio};
use thiserror::Error;
#[derive(Debug, Error)]
pub enum OvcError {
    #[error("ovc não encontrado")]
    NotFound,
    #[error("falha ao iniciar ovc: {0}")]
    Spawn(String),
}
pub fn executable() -> Option<std::path::PathBuf> {
    ["/usr/bin/ovc", "/usr/local/bin/ovc"]
        .iter()
        .map(std::path::PathBuf::from)
        .find(|p| p.is_file())
        .or_else(|| {
            std::env::var_os("PATH").and_then(|path| {
                std::env::split_paths(&path)
                    .map(|p| p.join("ovc"))
                    .find(|p| p.is_file())
            })
        })
}
pub fn run(args: &[String]) -> Result<(String, i32), OvcError> {
    let exe = executable().ok_or(OvcError::NotFound)?;
    let out = Command::new(exe)
        .args(args)
        .stdin(Stdio::inherit())
        .output()
        .map_err(|e| OvcError::Spawn(e.to_string()))?;
    let text =
        String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr);
    Ok((text, out.status.code().unwrap_or(1)))
}
