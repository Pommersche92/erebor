use crossterm::event;
use erebor_engine::{GameContext, render_game_context};
use ratatui::Terminal;
use std::io;

use crate::event_handler::handle_event;

/// Hauptspielschleife - rendert und verarbeitet Events bis zum Spielende
pub fn run<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    ctx: &mut GameContext,
) -> Result<(), io::Error> {
    loop {
        // Render aktuellen Zustand
        terminal.draw(|f| render_game_context(f, ctx))?;

        // Warte auf Event und verarbeite es
        let event = event::read()?;
        let should_quit = handle_event(ctx, event);

        if should_quit {
            break;
        }
    }

    Ok(())
}
