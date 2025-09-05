mod domain;
mod application;
mod infrastructure;
mod presentation;

use std::{io, time::Duration};
use tokio;
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use tui::{
    backend::CrosstermBackend,
    Terminal,
};

use crate::{
    presentation::tui::{App, Events, Event, draw},
    infrastructure::persistence::create_sqlite_pool,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app state
    let mut app = App::new();
    let events = Events::new(Duration::from_millis(100));

    // Setup database
    let pool = create_sqlite_pool("sqlite:nukar.db").await?;

    // Run the main loop
    loop {
        terminal.draw(|f| draw(f, &app))?;

        match events.next()? {
            Event::Input(key) => match key {
                KeyCode::Char('q') => {
                    app.should_quit = true;
                }
                KeyCode::Tab => {
                    app.next_tab();
                }
                KeyCode::BackTab => {
                    app.previous_tab();
                }
                _ => {}
            },
            Event::Tick => {}
        }

        if app.should_quit {
            break;
        }
    }

    // Cleanup
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    Ok(())
}
