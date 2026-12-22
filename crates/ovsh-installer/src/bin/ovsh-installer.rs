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
                        0 => installation_wizard(terminal)?,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WizardStep {
    Welcome,
    License,
    Hardware,
    Storage,
    Administrator,
    Network,
    Deployment,
    Review,
    Progress,
    Completed,
}

impl WizardStep {
    fn index(self) -> usize {
        match self {
            Self::Welcome => 0,
            Self::License => 1,
            Self::Hardware => 2,
            Self::Storage => 3,
            Self::Administrator => 4,
            Self::Network => 5,
            Self::Deployment => 6,
            Self::Review => 7,
            Self::Progress => 8,
            Self::Completed => 9,
        }
    }

    fn previous(self) -> Option<Self> {
        match self {
            Self::Welcome => None,
            Self::License => Some(Self::Welcome),
            Self::Hardware => Some(Self::License),
            Self::Storage => Some(Self::Hardware),
            Self::Administrator => Some(Self::Storage),
            Self::Network => Some(Self::Administrator),
            Self::Deployment => Some(Self::Network),
            Self::Review => Some(Self::Deployment),
            Self::Progress | Self::Completed => Some(Self::Review),
        }
    }
}

struct WizardState {
    step: WizardStep,
    config: InstallConfig,
    password: String,
    disks: Vec<ovsh_installer::InstallDisk>,
    hardware: Vec<ovsh_installer::Check>,
    message: String,
}

fn installation_wizard(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut state = WizardState {
        step: WizardStep::Welcome,
        config: InstallConfig::default(),
        password: String::new(),
        disks: Vec::new(),
        hardware: Vec::new(),
        message: String::new(),
    };
    loop {
        terminal.draw(|frame| draw_wizard(frame, &state))?;
        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Esc => {
                    if state.step == WizardStep::Completed {
                        return Ok(());
                    }
                    state.message = "Installation cancelled. No disk was modified.".into();
                    if state.step == WizardStep::Welcome {
                        return Ok(());
                    }
                }
                KeyCode::Left | KeyCode::Backspace => {
                    if let Some(previous) = state.step.previous() {
                        state.step = previous;
                        state.message.clear();
                    }
                }
                KeyCode::Enter | KeyCode::Right | KeyCode::Tab => {
                    if state.step == WizardStep::Review {
                        let confirmation =
                            read_line(terminal, "Type INSTALL OPENVCP OS to begin", false)?;
                        if confirmation != "INSTALL OPENVCP OS" {
                            state.message =
                                "Confirmation did not match. The disk was not modified.".into();
                            continue;
                        }
                        state.step = WizardStep::Progress;
                        terminal.draw(|frame| draw_wizard(frame, &state))?;
                        match install_to_disk(&state.config, &state.password) {
                            Ok(()) => {
                                state.step = WizardStep::Completed;
                                state.message =
                                    "Installation verified. Remove the ISO and reboot.".into();
                            }
                            Err(error) => {
                                state.message = format!("Installation failed: {error}");
                            }
                        }
                        continue;
                    }
                    match state.step {
                        WizardStep::Hardware => {
                            state.hardware = ovsh_installer::hardware_preflight()
                        }
                        WizardStep::Storage => {
                            state.disks = discover_install_disks().unwrap_or_default();
                            if let Some(disk) = state.disks.first() {
                                state.config.system_disk = Some(disk.path.clone());
                                state.config.storage.disk = Some(disk.path.clone());
                                state.config.explicit_confirmation = true;
                            }
                        }
                        WizardStep::Administrator => {
                            let password =
                                read_line(terminal, "Administrator password for openvcp", true)?;
                            let confirmation =
                                read_line(terminal, "Confirm administrator password", true)?;
                            validate_admin_password(&password, &confirmation)
                                .map_err(|error| error.to_string())?;
                            state.password = password;
                        }
                        _ => {}
                    }
                    state.step = match state.step {
                        WizardStep::Welcome => WizardStep::License,
                        WizardStep::License => WizardStep::Hardware,
                        WizardStep::Hardware => WizardStep::Storage,
                        WizardStep::Storage => WizardStep::Administrator,
                        WizardStep::Administrator => WizardStep::Network,
                        WizardStep::Network => WizardStep::Deployment,
                        WizardStep::Deployment => WizardStep::Review,
                        WizardStep::Progress | WizardStep::Completed => WizardStep::Completed,
                        WizardStep::Review => WizardStep::Review,
                    };
                }
                _ => {}
            }
        }
    }
}

fn draw_wizard(frame: &mut ratatui::Frame, state: &WizardState) {
    let area = frame.area();
    frame.render_widget(
        Block::default().style(Style::default().bg(BACKGROUND)),
        area,
    );
    let columns = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(25), Constraint::Min(40)])
        .split(area);
    let steps = [
        "Welcome",
        "License",
        "Hardware",
        "Storage",
        "Administrator",
        "Network",
        "Deployment",
        "Review",
        "Progress",
        "Completed",
    ];
    let sidebar = steps
        .iter()
        .enumerate()
        .map(|(index, name)| {
            let marker = if index == state.step.index() {
                ">"
            } else {
                " "
            };
            ListItem::new(format!("{marker} {name}")).style(
                Style::default()
                    .fg(if index == state.step.index() {
                        TEXT_SELECTED
                    } else {
                        TEXT_SECONDARY
                    })
                    .bg(if index == state.step.index() {
                        SURFACE_ACTIVE
                    } else {
                        SURFACE
                    }),
            )
        })
        .collect::<Vec<_>>();
    frame.render_widget(
        List::new(sidebar)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(BORDER))
                    .title("Installation steps"),
            )
            .style(Style::default().bg(SURFACE)),
        columns[0],
    );
    let title = steps[state.step.index()];
    let body = match state.step {
        WizardStep::Welcome => "OpenVCP OS\nOpen Virtual Compute Platform\n\nThis wizard installs the system to a selected disk.",
        WizardStep::License => "OpenVCP OS license\n\nReview the license shipped with this appliance before continuing.",
        WizardStep::Hardware => "Hardware validation\n\nHardware checks run on the next step. Critical incompatibilities block installation.",
        WizardStep::Storage => "Storage configuration\n\nSelect the detected target disk. No disk is modified until Install is confirmed.",
        WizardStep::Administrator => "Administrator configuration\n\nThe local administrator is openvcp. Password input is masked and never logged.",
        WizardStep::Network => "Management network\n\nThe initial profile uses DHCP. Static network fields remain configurable in the next installer revision.",
        WizardStep::Deployment => "Deployment mode\n\nStandalone node\nRole: Control Plane + Compute",
        WizardStep::Review => "Configuration review\n\nThe final Install action will erase the selected disk.\n\nPress Next and type INSTALL OPENVCP OS to continue.",
        WizardStep::Progress => "Installation in progress\n\nPreparing disk, extracting rootfs and installing the bootloader.",
        WizardStep::Completed => "OpenVCP OS installation completed\n\nRemove the ISO and press Enter to reboot.",
    };
    let details = format!(
        "{body}\n\n{}",
        if state.disks.is_empty() {
            "Disk: not selected"
        } else {
            "Disk: detected"
        }
    );
    let footer = if state.step == WizardStep::Completed {
        "Reboot: Enter    Back: Esc"
    } else {
        "Next: Enter    Back: Left/Backspace    Cancel: Esc"
    };
    let content = format!("{details}\n\n{}\n\n{footer}", state.message);
    frame.render_widget(
        Paragraph::new(content)
            .wrap(Wrap { trim: true })
            .style(Style::default().fg(TEXT_PRIMARY).bg(SURFACE))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(BORDER))
                    .title(title),
            ),
        columns[1],
    );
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
