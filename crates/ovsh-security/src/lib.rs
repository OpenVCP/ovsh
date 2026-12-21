use thiserror::Error;
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SecurityError {
    #[error("execução externa bloqueada para: {0}")]
    Denied(String),
}
pub fn authorize_external(program: &str) -> Result<(), SecurityError> {
    let name = std::path::Path::new(program)
        .file_name()
        .and_then(|v| v.to_str())
        .unwrap_or(program);
    if ["sh", "ash", "bash", "zsh", "fish", "ovsh"].contains(&name) {
        Err(SecurityError::Denied(name.into()))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blocks_shell_escape() {
        assert!(authorize_external("/bin/sh").is_err());
    }
}
