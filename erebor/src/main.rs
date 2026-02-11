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

//! Main entry point for the Erebor roguelike game.
//!
//! This module initializes the terminal, sets up the game context with
//! Lord of the Rings themed menus and logo, and runs the main game loop.

mod event_handler;
mod game_loop;
mod terminal;
mod theme;

use erebor_engine::GameContext;
use std::io;

/// Main entry point - initializes terminal, game context, and runs the game loop
fn main() -> Result<(), io::Error> {
    // Initialize terminal
    let mut terminal = terminal::setup_terminal()?;

    // Create game context with theming
    let logo = theme::get_logo();
    let main_menu_items = theme::create_main_menu_items();
    let pause_menu_items = theme::create_pause_menu_items();
    let mut game_context = GameContext::new(main_menu_items, pause_menu_items, logo);

    // Run game loop
    let result = game_loop::run(&mut terminal, &mut game_context);

    // Restore terminal state
    terminal::restore_terminal(&mut terminal)?;

    result
}
