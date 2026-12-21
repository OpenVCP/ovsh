use ovsh_core::ShellContext;
use std::io::{self, BufRead, Write};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|v| v == "--help" || v == "-h") {
        println!("OVSH Open Virtual Shell\n\novsh [--interactive] [-c comando] [script.ovsh]\n\nSem interpretador shell externo. Use ovc para administração.");
        return;
    }
    if args.iter().any(|v| v == "--version" || v == "-V") {
        println!("ovsh {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    let profile = ovsh_config::detect_profile();
    let mut context = ShellContext {
        profile: profile.id,
        appliance: profile.appliance,
        ..Default::default()
    };
    let mut history = ovsh_history::History::new();
    if let Some(index) = args.iter().position(|v| v == "-c") {
        let command = args.get(index + 1).cloned().unwrap_or_default();
        std::process::exit(run_line(&command, &mut context, &mut history));
    }
    if let Some(script) = args.iter().find(|v| v.ends_with(".ovsh")) {
        match std::fs::read_to_string(script) {
            Ok(contents) => {
                for line in contents.lines() {
                    if args.iter().any(|arg| arg == "--check") {
                        if let Err(error) = ovsh_parser::parse(line) {
                            eprintln!("ovsh: {error}");
                            std::process::exit(2);
                        }
                        continue;
                    }
                    let code = run_line(line, &mut context, &mut history);
                    if code != 0 {
                        std::process::exit(code);
                    }
                }
            }
            Err(e) => {
                eprintln!("ovsh: {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    repl(&mut context, &mut history);
}

fn run_line(line: &str, context: &mut ShellContext, history: &mut ovsh_history::History) -> i32 {
    let parsed = match ovsh_parser::parse(line) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("ovsh: {e}");
            return 2;
        }
    };
    history.add(line);
    for command in parsed.commands {
        let result = ovsh_runtime::execute(&command, context);
        if !result.output.is_empty() {
            print!("{}", result.output);
            if !result.output.ends_with('\n') {
                println!();
            }
        }
        if result.should_exit {
            return result.exit_code;
        }
        if result.exit_code != 0 {
            return result.exit_code;
        }
    }
    0
}

fn repl(context: &mut ShellContext, history: &mut ovsh_history::History) {
    let stdin = io::stdin();
    let mut input = String::new();
    let user = std::env::var("USER").unwrap_or_else(|_| "admin".into());
    let system = ovsh_terminal::identity(&context.profile, context.mode.name());
    print!("{}", ovsh_terminal::welcome(&system, true));
    loop {
        print!("{}", ovsh_terminal::prompt(&user, &system, true));
        let _ = io::stdout().flush();
        input.clear();
        match stdin.lock().read_line(&mut input) {
            Ok(0) => break,
            Ok(_) => if run_line(input.trim_end(), context, history) != 0 {},
            Err(e) => {
                eprintln!("ovsh: {e}");
                break;
            }
        }
    }
}
