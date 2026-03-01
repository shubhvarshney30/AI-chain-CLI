pub mod app;
pub mod handlers;
pub mod theme;
pub mod ui;

use std::io;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use crate::db::Database;
use app::App;

const TICK_RATE_MS: u64 = 200;

/// Main entry point for the TUI.
pub fn run(db: &Database) -> Result<()> {
    // Setup terminal
    enable_raw_mode().context("Failed to enable raw mode")?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)
        .context("Failed to enter alternate screen")?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend).context("Failed to create terminal")?;
    terminal.clear()?;

    // Create app state
    let mut app = App::new(db)?;

    // Run event loop
    let result = run_loop(&mut terminal, &mut app, db);

    // Restore terminal
    disable_raw_mode().context("Failed to disable raw mode")?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )
    .context("Failed to leave alternate screen")?;
    terminal.show_cursor().context("Failed to show cursor")?;

    result
}

fn run_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
    db: &Database,
) -> Result<()> {
    let tick_rate = Duration::from_millis(TICK_RATE_MS);
    let mut last_tick = Instant::now();

    loop {
        // Draw
        terminal.draw(|f| ui::render(f, app))?;

        // Poll for events
        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or_else(|| Duration::from_secs(0));

        if event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                let needs_refresh = handlers::handle_key(app, key, db)?;
                if needs_refresh {
                    app.refresh_all(db)?;
                }
            }
        }

        // Tick
        if last_tick.elapsed() >= tick_rate {
            app.tick += 1;

            // Periodic refresh for timer display
            if app.tick % 5 == 0 {
                app.refresh_timer(db)?;
            }

            last_tick = Instant::now();
        }

        if !app.running {
            return Ok(());
        }
    }
}
