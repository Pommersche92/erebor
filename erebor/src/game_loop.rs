// Erebor - A Lord of the Rings themed roguelike game
// Copyright (C) 2026  Raimo
//
// This program is free software; you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation; either version 2 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along
// with this program; if not, write to the Free Software Foundation, Inc.,
// 51 Franklin Street, Fifth Floor, Boston, MA 02110-1301 USA.

//! Main game loop implementation.
//!
//! This module contains the core game loop that continuously renders the
//! current game state and processes events until the player quits.

use crossterm::event;
use erebor_engine::{GameContext, render_game_context};
use ratatui::Terminal;
use std::io;

use crate::event_handler::handle_event;

/// Main game loop - renders and processes events until game exit
pub fn run<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    ctx: &mut GameContext,
) -> Result<(), io::Error> {
    loop {
        // Render current state
        terminal.draw(|f| render_game_context(f, ctx))?;

        // Wait for event and process it
        let event = event::read()?;
        let should_quit = handle_event(ctx, event);

        if should_quit {
            break;
        }
    }

    Ok(())
}
