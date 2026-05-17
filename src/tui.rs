use std::io::{self, Stdout};
use std::time::Duration;

use ratatui::crossterm::{
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use crate::{
    app::App,
    cli::{Algorithm, Mode, Style},
    theme::Theme,
    ui,
};

const TICK_MS: u64 = 100;

pub fn run(
    seed: u64,
    mode: Mode,
    style: Style,
    algorithm: Algorithm,
    theme: Box<dyn Theme>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut terminal = setup()?;
    let mut app = App::new(seed, mode, style, algorithm, theme);
    let result = event_loop(&mut terminal, &mut app);
    teardown(terminal)?;
    result
}

fn event_loop(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    app: &mut App,
) -> Result<(), Box<dyn std::error::Error>> {
    loop {
        terminal.draw(|frame| ui::draw(frame, app))?;

        if event::poll(Duration::from_millis(TICK_MS))? {
            match event::read()? {
                Event::Key(key) => {
                    let ctrl_c = key.code == KeyCode::Char('c')
                        && key.modifiers.contains(KeyModifiers::CONTROL);
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                        _ if ctrl_c => return Ok(()),
                        KeyCode::Char('r') => app.regenerate(),
                        KeyCode::Char('m') => app.cycle_mode(),
                        KeyCode::Char('v') => app.cycle_style(),
                        KeyCode::Char('a') => app.cycle_algorithm(),
                        KeyCode::Char('g') => app.replay_growth(),
                        KeyCode::Char('s') => app.show_info = !app.show_info,
                        KeyCode::Char('?') => app.show_help = !app.show_help,
                        _ => {}
                    }
                }
                Event::Resize(..) => {}
                _ => {}
            }
        }

        app.on_tick();
    }
}

fn setup() -> Result<Terminal<CrosstermBackend<Stdout>>, Box<dyn std::error::Error>> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(io::stdout());
    Ok(Terminal::new(backend)?)
}

fn teardown(
    mut terminal: Terminal<CrosstermBackend<Stdout>>,
) -> Result<(), Box<dyn std::error::Error>> {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    Ok(())
}
