pub fn prompt(user: &str, appliance: &str, profile: &str, mode: &str, color: bool) -> String {
    let suffix = if mode == "OPERATIONAL" { ">" } else { "#" };
    let plain = format!("{user}@{appliance}[{profile}:{mode}] {suffix} ");
    if color && std::env::var_os("NO_COLOR").is_none() {
        format!("\x1b[38;5;141m{plain}\x1b[0m")
    } else {
        plain
    }
}
