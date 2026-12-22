use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ovsh_installer::{
    discover_install_disks, hardware_preflight, install_to_disk, plan, render_plan,
    validate_admin_password, InstallConfig, InstallerMode,
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, List, ListItem, Paragraph, Wrap},
    Terminal,
};
use std::io;
use std::path::Path;

const BACKGROUND: Color = Color::Rgb(21, 38, 48);
const SURFACE: Color = Color::Rgb(23, 36, 43);
const SURFACE_ACTIVE: Color = Color::Rgb(74, 174, 217);
const BORDER: Color = Color::Rgb(33, 51, 59);
const PRIMARY: Color = Color::Rgb(74, 174, 217);
const TEXT_PRIMARY: Color = Color::Rgb(234, 237, 240);
const TEXT_SECONDARY: Color = Color::Rgb(172, 186, 195);
const TEXT_SELECTED: Color = Color::Rgb(21, 38, 48);

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if let Some(index) = args.iter().position(|arg| arg == "--auto-install") {
        let disk = args.get(index + 1).ok_or("--auto-install exige um disco")?;
        let mut config = InstallConfig::default();
        config.system_disk = Some(disk.clone());
        config.storage.disk = Some(disk.clone());
        config.explicit_confirmation = true;
        eprint!("OpenVCP administrator password: ");
        let mut password = String::new();
        io::stdin().read_line(&mut password)?;
        let password = password.trim_end_matches(['\r', '\n']);
        validate_admin_password(password, password)?;
        install_to_disk(&config, password)?;
        println!("OpenVCP persistent installation completed");
        return Ok(());
    }
    if let Some(index) = args.iter().position(|arg| arg == "--manifest") {
        let path = args.get(index + 1).ok_or("--manifest exige um caminho")?;
        let config = ovsh_installer::load_config(Path::new(path))?;
        ovsh_installer::validate(&config).map_err(|errors| errors.join("; "))?;
        if let Some(network_index) = args.iter().position(|arg| arg == "--network-config") {
            let output = args
                .get(network_index + 1)
                .ok_or("--network-config exige um caminho")?;
            std::fs::write(output, ovsh_installer::render_network_config(&config)?)?;
        }
        println!("{}", render_plan(&plan(config, InstallerMode::Automated)));
        return Ok(());
    }
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    let result = run(&mut terminal);
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    result
}

fn run(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut selected = 0usize;
    let menu = [
        "Install OpenVCP OS to disk",
        "View installation plan",
        "Administrator setup",
        "Hardware preflight",
        "Recovery diagnostics",
        "Exit",
    ];
    loop {
        terminal.draw(|frame| {
            let area = frame.area();
            frame.render_widget(
                Block::default().style(Style::default().bg(BACKGROUND)),
                area,
            );
            let rows = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(5),
                    Constraint::Min(8),
                    Constraint::Length(2),
                ])
                .split(area);
            let header = Paragraph::new("OPENVCP OS\nOpen Virtual Compute Platform")
                .style(
                    Style::default()
                        .fg(PRIMARY)
                        .bg(SURFACE)
                        .add_modifier(Modifier::BOLD),
                )
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(BORDER))
                        .title("Official installer"),
                );
            frame.render_widget(header, rows[0]);
            let items = menu
                .iter()
                .enumerate()
                .map(|(index, item)| {
                    let marker = if index == selected { "> " } else { "  " };
                    ListItem::new(format!("{marker}{item}")).style(
                        Style::default()
                            .fg(if index == selected {
                                TEXT_SELECTED
                            } else {
                                TEXT_SECONDARY
                            })
                            .bg(if index == selected {
                                SURFACE_ACTIVE
                            } else {
                                SURFACE
                            }),
                    )
                })
                .collect::<Vec<_>>();
            frame.render_widget(
                List::new(items).block(
                    Block::default()
                        .borders(Borders::ALL)
                        .style(Style::default().bg(SURFACE).fg(TEXT_PRIMARY))
                        .border_style(Style::default().fg(BORDER))
                        .title("OpenVCP OS installer"),
                ),
                rows[1],
            );
            frame.render_widget(
                Paragraph::new("Next: Enter   Back: Esc   Up/Down: select")
                    .style(Style::default().fg(TEXT_SECONDARY).bg(BACKGROUND)),
                rows[2],
            );
        })?;
        if event::poll(std::time::Duration::from_millis(250))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Up => selected = selected.saturating_sub(1),
                    KeyCode::Down => selected = (selected + 1).min(menu.len() - 1),
                    KeyCode::Esc => break,
                    KeyCode::Enter => match selected {
                        0 => persistent_install(terminal)?,
                        1 => show_text(
                            terminal,
                            &render_plan(&plan(InstallConfig::default(), InstallerMode::Preview)),
                        )?,
                        2 => administrator_setup(terminal)?,
                        3 => show_text(
                            terminal,
                            &hardware_preflight()
                                .into_iter()
                                .map(|check| {
                                    format!("{:?} {}: {}", check.status, check.name, check.evidence)
                                })
                                .collect::<Vec<_>>()
                                .join("\n"),
                        )?,
                        4 => show_text(
                            terminal,
                            "Recovery is restricted to diagnostics that do not modify the disk.",
                        )?,
                        _ => break,
                    },
                    _ => {}
                }
            }
        }
    }
    Ok(())
}

fn read_line(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    label: &str,
    secret: bool,
) -> Result<String, Box<dyn std::error::Error>> {
    let mut value = String::new();
    loop {
        terminal.draw(|frame| {
            let shown = if secret {
                "*".repeat(value.chars().count())
            } else {
                value.clone()
            };
            frame.render_widget(
                Paragraph::new(format!("{label}\n\n{shown}\n\nNext: Enter    Back: Esc"))
                    .style(Style::default().fg(TEXT_PRIMARY).bg(SURFACE))
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_style(Style::default().fg(BORDER))
                            .title("OpenVCP OS installer"),
                    ),
                frame.area(),
            );
        })?;
        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char(character) => value.push(character),
                KeyCode::Backspace => {
                    value.pop();
                }
                KeyCode::Enter => return Ok(value),
                KeyCode::Esc => return Err("operação cancelada".into()),
                _ => {}
            }
        }
    }
}

fn persistent_install(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let disks = discover_install_disks().unwrap_or_default();
    let inventory = if disks.is_empty() {
        "Nenhum disco físico foi detectado.".to_string()
    } else {
        disks
            .iter()
            .map(|disk| {
                format!(
                    "{}  {} bytes  {}",
                    disk.path,
                    disk.size_bytes,
                    if disk.model.is_empty() {
                        "UNKNOWN"
                    } else {
                        &disk.model
                    }
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    show_text(terminal, &format!("Discos elegíveis:\n\n{inventory}\n\nA instalação apagará completamente o disco escolhido."))?;
    let disk = read_line(terminal, "Dispositivo alvo, por exemplo /dev/vda", false)?;
    let confirmation = read_line(terminal, "Digite INSTALL OPENVCP OS para confirmar", false)?;
    if confirmation != "INSTALL OPENVCP OS" {
        return show_text(
            terminal,
            "Instalação cancelada. A confirmação exata não foi fornecida.",
        );
    }
    let password = read_line(terminal, "Senha para o usuário openvcp", true)?;
    let password_confirmation = read_line(terminal, "Confirme a senha", true)?;
    validate_admin_password(&password, &password_confirmation)
        .map_err(|error| error.to_string())?;
    let config = InstallConfig {
        system_disk: Some(disk.clone()),
        explicit_confirmation: true,
        storage: ovsh_installer::StorageConfig {
            disk: Some(disk),
            ..Default::default()
        },
        ..Default::default()
    };
    let result = install_to_disk(&config, &password);
    if result.is_ok() {
        show_text(
            terminal,
            "OpenVCP OS instalado no disco. Remova a mídia de instalação e reinicie.",
        )?;
    } else if let Err(error) = result {
        show_text(terminal, &format!("Falha na instalação: {error}"))?;
    }
    Ok(())
}

fn administrator_setup(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut password = read_secret(terminal, "Password for openvcp")?;
    let mut confirmation = read_secret(terminal, "Confirm password")?;
    let result = validate_admin_password(&password, &confirmation);
    password.clear();
    confirmation.clear();
    match result {
        Ok(()) => show_text(terminal, "Administrator openvcp configured for this installation plan.\nThe password was not displayed or logged."),
        Err(error) => show_text(terminal, &format!("Password rejected: {error}")),
    }
}

fn read_secret(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    label: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let mut value = String::new();
    loop {
        terminal.draw(|frame| {
            frame.render_widget(
                Paragraph::new(format!(
                    "{label}\n\nEnter text without echo. Next: Enter    Back: Esc"
                ))
                .style(Style::default().fg(TEXT_PRIMARY).bg(SURFACE))
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(Style::default().fg(BORDER))
                        .title("OpenVCP administrator"),
                ),
                frame.area(),
            )
        })?;
        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char(character) => value.push(character),
                KeyCode::Backspace => {
                    value.pop();
                }
                KeyCode::Enter => return Ok(value),
                KeyCode::Esc => return Err("operação cancelada".into()),
                _ => {}
            }
        }
    }
}

fn show_text(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    text: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    loop {
        terminal.draw(|frame| {
            frame.render_widget(
                Paragraph::new(format!("{text}\n\nNext: Enter    Back: Esc"))
                    .style(Style::default().fg(TEXT_PRIMARY).bg(SURFACE))
                    .wrap(Wrap { trim: true })
                    .block(
                        Block::default()
                            .borders(Borders::ALL)
                            .border_style(Style::default().fg(BORDER))
                            .title("OpenVCP result"),
                    ),
                frame.area(),
            )
        })?;
        if event::poll(std::time::Duration::from_millis(250))? {
            if let Event::Key(key) = event::read()? {
                if matches!(key.code, KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q')) {
                    break;
                }
            }
        }
    }
    Ok(())
}
