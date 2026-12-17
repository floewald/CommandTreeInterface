use std::io::{self, Stdout};
use std::time::{Duration, Instant};

use ratatui::crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use crate::{app::App, ui};

const TICK: Duration = Duration::from_millis(100);

pub fn run(mut app: App) -> Result<(), Box<dyn std::error::Error>> {
    // Auto detection has already accounted for NO_COLOR. Explicit colour
    // selections should also take effect in the crossterm backend.
    ratatui::crossterm::style::force_color_output(app.depth != crate::color::ColorDepth::Off);
    let mut terminal = setup()?;
    let result = event_loop(&mut terminal, &mut app);
    teardown(terminal)?;
    result
}

fn event_loop(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    app: &mut App,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut next_tick = Instant::now() + TICK;
    let mut redraw = true;
    loop {
        if redraw {
            terminal.draw(|frame| ui::draw(frame, app))?;
            redraw = false;
        }
        if event::poll(next_tick.saturating_duration_since(Instant::now()))? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    redraw = true;
                    let ctrl_c = key.code == KeyCode::Char('c')
                        && key.modifiers.contains(KeyModifiers::CONTROL);
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                        _ if ctrl_c => return Ok(()),
                        KeyCode::Char('p') => app.ascii = !app.ascii,
                        KeyCode::Char('t') | KeyCode::Right => app.cycle_theme(false),
                        KeyCode::Char('T') | KeyCode::Left => app.cycle_theme(true),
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
                Event::Resize(..) => redraw = true,
                _ => {}
            }
        }

        if Instant::now() >= next_tick {
            redraw |= app.on_tick();
            next_tick = Instant::now() + TICK;
        }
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
