use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ovsh_installer::{hardware_preflight, plan, render_plan, InstallConfig, InstallerMode};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, List, ListItem, Paragraph, Wrap},
    Terminal,
};
use std::io;

fn main() -> Result<(), Box<dyn std::error::Error>> {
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
        "Start installation plan",
        "Hardware preflight",
        "Recovery diagnostics",
        "Exit",
    ];
    loop {
        terminal.draw(|frame| {
            let area = frame.area();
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
                        .fg(Color::Rgb(195, 166, 241))
                        .add_modifier(Modifier::BOLD),
                )
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title("Official installer"),
                );
            frame.render_widget(header, rows[0]);
            let items = menu
                .iter()
                .enumerate()
                .map(|(index, item)| {
                    let marker = if index == selected { "> " } else { "  " };
                    ListItem::new(format!("{marker}{item}"))
                })
                .collect::<Vec<_>>();
            frame.render_widget(
                List::new(items).block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title("LAB/PREVIEW only"),
                ),
                rows[1],
            );
            frame.render_widget(
                Paragraph::new("Up/Down select  Enter open  Esc exit"),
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
                        0 => show_text(terminal, &render_plan(&plan(InstallConfig::default(), InstallerMode::Lab)))?,
                        1 => show_text(terminal, &hardware_preflight().into_iter().map(|check| format!("{:?} {}: {}", check.status, check.name, check.evidence)).collect::<Vec<_>>().join("\n"))?,
                        2 => show_text(terminal, "Recovery is restricted to non-destructive diagnostics in this release.")?,
                        _ => break,
                    },
                    _ => {}
                }
            }
        }
    }
    Ok(())
}

fn show_text(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    text: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    loop {
        terminal.draw(|frame| {
            frame.render_widget(
                Paragraph::new(text).wrap(Wrap { trim: true }).block(
                    Block::default()
                        .borders(Borders::ALL)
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
