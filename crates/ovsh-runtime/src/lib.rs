use ovsh_core::{CommandResult, ModeState, ShellContext, Value};
use ovsh_parser::Command;
use std::process::Command as ProcessCommand;

pub fn execute(command: &Command, context: &mut ShellContext) -> CommandResult {
    match command.name.as_str() {
        "help" => CommandResult::ok("builtins: help version clear exit logout history echo print set unset env pwd cd whoami hostname uptime context profile mode status preflight install recovery ovc"),
        "version" => CommandResult::ok(env!("CARGO_PKG_VERSION")),
        "clear" => CommandResult::ok("\x1b[2J\x1b[H"),
        "exit" | "logout" => CommandResult::exit(),
        "echo" | "print" => CommandResult::ok(command.args.join(" ")),
        "set" => { if command.args.len() < 2 { return CommandResult::error("uso: set NOME VALOR"); } context.variables.insert(command.args[0].clone(), Value::String(command.args[1..].join(" "))); CommandResult::ok("") },
        "unset" => { if let Some(name) = command.args.first() { context.variables.remove(name); } CommandResult::ok("") },
        "env" => CommandResult::ok(context.variables.iter().map(|(k, v)| format!("{k}={}", v.as_string())).collect::<Vec<_>>().join("\n")),
        "pwd" => std::env::current_dir().map(|v| CommandResult::ok(v.display().to_string())).unwrap_or_else(|e| CommandResult::error(e.to_string())),
        "cd" => { let target = command.args.first().map(String::as_str).unwrap_or("/"); match std::env::set_current_dir(target) { Ok(()) => CommandResult::ok(""), Err(e) => CommandResult::error(e.to_string()) } },
        "whoami" => CommandResult::ok(std::env::var("USER").unwrap_or_else(|_| "UNKNOWN".into())),
        "hostname" => std::fs::read_to_string("/etc/hostname").map(|v| CommandResult::ok(v.trim())).unwrap_or_else(|_| CommandResult::ok("UNKNOWN")),
        "uptime" => std::fs::read_to_string("/proc/uptime").map(|v| CommandResult::ok(v.split_whitespace().next().unwrap_or("UNKNOWN"))).unwrap_or_else(|_| CommandResult::ok("UNAVAILABLE")),
        "context" => CommandResult::ok(format!("profile={} appliance={} mode={}", context.profile, context.appliance, context.mode.name())),
        "profile" => CommandResult::ok(&context.profile),
        "mode" => { if let Some(mode) = command.args.first() { context.mode = match mode.to_ascii_lowercase().as_str() { "operational" => ModeState::Operational, "configuration" => ModeState::Configuration, "maintenance" => ModeState::Maintenance, "recovery" => ModeState::Recovery, "debug" => ModeState::Debug, "automation" => ModeState::Automation, "tenant" => ModeState::Tenant, _ => return CommandResult::error("modo desconhecido") }; } CommandResult::ok(context.mode.name()) },
        "status" => CommandResult::ok(format!("profile={} appliance={} mode={}", context.profile, context.appliance, context.mode.name())),
        "preflight" => {
            let checks = ovsh_installer::hardware_preflight();
            CommandResult::ok(checks.into_iter().map(|check| format!("{:?} {}: {}", check.status, check.name, check.evidence)).collect::<Vec<_>>().join("\n"))
        }
        "install" => {
            if command.args.first().map(String::as_str) != Some("plan") {
                return CommandResult::error("uso seguro: install plan [lab|preview] [--manifest caminho]");
            }
            let mode = match command.args.get(1).map(String::as_str).unwrap_or("lab") {
                "lab" => ovsh_installer::InstallerMode::Lab,
                "preview" => ovsh_installer::InstallerMode::Preview,
                _ => return CommandResult::error("modo do instalador deve ser lab ou preview"),
            };
            let config = if let Some(index) = command.args.iter().position(|arg| arg == "--manifest") {
                let path = match command.args.get(index + 1) { Some(path) => std::path::Path::new(path), None => return CommandResult::error("--manifest exige um caminho") };
                match ovsh_installer::load_config(path) { Ok(config) => config, Err(error) => return CommandResult::error(error) }
            } else {
                ovsh_installer::InstallConfig::default()
            };
            if let Err(errors) = ovsh_installer::validate(&config) { return CommandResult::error(errors.join("; ")); }
            CommandResult::ok(ovsh_installer::render_plan(&ovsh_installer::plan(config, mode)))
        }
        "recovery" => CommandResult::ok("recovery está limitado a diagnóstico não destrutivo"),
        "history" => CommandResult::ok("history is maintained by the session"),
        "ovc" => match ovsh_ovc::run(&command.args) { Ok((output, code)) => CommandResult { output, exit_code: code, should_exit: false }, Err(e) => CommandResult::error(e.to_string()) },
        name => run_external(name, &command.args),
    }
}

fn run_external(name: &str, args: &[String]) -> CommandResult {
    if let Err(e) = ovsh_security::authorize_external(name) {
        return CommandResult::error(e.to_string());
    }
    let output = ProcessCommand::new(name).args(args).output();
    match output {
        Ok(out) => CommandResult {
            output: String::from_utf8_lossy(&out.stdout).to_string()
                + &String::from_utf8_lossy(&out.stderr),
            exit_code: out.status.code().unwrap_or(1),
            should_exit: false,
        },
        Err(e) => CommandResult::error(e.to_string()),
    }
}
