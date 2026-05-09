use std::io::{self, Stdout};
use std::time::Duration;

use ratatui::crossterm::{
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use crate::{cli::Mode, ui};

pub fn run(seed: u64, mode: Mode) -> Result<(), Box<dyn std::error::Error>> {
    let mut terminal = setup()?;
    let result = event_loop(&mut terminal, seed, &mode);
    teardown(terminal)?;
    result
}

fn event_loop(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    seed: u64,
    mode: &Mode,
) -> Result<(), Box<dyn std::error::Error>> {
    loop {
        terminal.draw(|frame| ui::draw(frame, seed, mode))?;

        if event::poll(Duration::from_millis(200))? {
            match event::read()? {
                Event::Key(key) => {
                    let quit = key.code == KeyCode::Char('q');
                    let ctrl_c = key.code == KeyCode::Char('c')
                        && key.modifiers.contains(KeyModifiers::CONTROL);
                    if quit || ctrl_c {
                        return Ok(());
                    }
                }
                Event::Resize(..) => {} // ratatui redraws on next tick automatically
                _ => {}
            }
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

fn teardown(mut terminal: Terminal<CrosstermBackend<Stdout>>) -> Result<(), Box<dyn std::error::Error>> {
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    Ok(())
}
