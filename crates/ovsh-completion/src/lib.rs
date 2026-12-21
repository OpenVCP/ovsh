pub const BUILTINS: &[&str] = &[
    "help",
    "version",
    "clear",
    "exit",
    "logout",
    "history",
    "echo",
    "print",
    "set",
    "unset",
    "env",
    "pwd",
    "cd",
    "whoami",
    "hostname",
    "uptime",
    "context",
    "profile",
    "mode",
    "status",
    "preflight",
    "install",
    "recovery",
    "jobs",
    "fg",
    "bg",
    "kill",
    "wait",
    "ovc",
];
pub fn complete(prefix: &str) -> Vec<&'static str> {
    BUILTINS
        .iter()
        .copied()
        .filter(|v| v.starts_with(prefix))
        .collect()
}
