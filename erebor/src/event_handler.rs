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

//! Event handling for game input.
//!
//! This module processes keyboard events and routes them to the appropriate
//! handler based on the current game state (main menu, paused, or playing).

use crossterm::event::{Event, KeyEvent};
use erebor_engine::{GameContext, GameState, PlayerAction, ViewMode};

/// Processes events and returns whether the game should exit
pub fn handle_event(ctx: &mut GameContext, event: Event) -> bool {
    if let Event::Key(key) = event {
        match ctx.state {
            GameState::MainMenu => handle_main_menu_input(ctx, key),
            GameState::Paused => handle_pause_menu_input(ctx, key),
            GameState::Playing => handle_game_input(ctx, key),
        }
    } else {
        false
    }
}

/// Processes input in the main menu
fn handle_main_menu_input(ctx: &mut GameContext, key: KeyEvent) -> bool {
    let action = PlayerAction::from_key_menu(key);
    match action {
        PlayerAction::MenuUp => {
            ctx.main_menu.move_up();
            false
        }
        PlayerAction::MenuDown => {
            ctx.main_menu.move_down();
            false
        }
        PlayerAction::MenuSelect => {
            if let Some(menu_action) = ctx.main_menu.get_selected_action() {
                ctx.handle_menu_action(&menu_action)
            } else {
                false
            }
        }
        PlayerAction::Quit => true,
        _ => false,
    }
}

/// Processes input in the pause menu
fn handle_pause_menu_input(ctx: &mut GameContext, key: KeyEvent) -> bool {
    let action = PlayerAction::from_key_menu(key);
    match action {
        PlayerAction::MenuUp => {
            ctx.pause_menu.move_up();
            false
        }
        PlayerAction::MenuDown => {
            ctx.pause_menu.move_down();
            false
        }
        PlayerAction::MenuSelect => {
            if let Some(menu_action) = ctx.pause_menu.get_selected_action() {
                ctx.handle_menu_action(&menu_action)
            } else {
                false
            }
        }
        PlayerAction::Pause => {
            ctx.resume();
            false
        }
        PlayerAction::Quit => true,
        _ => false,
    }
}

/// Processes input during gameplay
fn handle_game_input(ctx: &mut GameContext, key: KeyEvent) -> bool {
    // Get the appropriate action based on view mode
    let action = if let Some(game) = &ctx.game {
        match game.view_mode {
            ViewMode::TopDown => PlayerAction::from_key(key),
            ViewMode::FirstPerson => PlayerAction::from_key_first_person(key),
        }
    } else {
        PlayerAction::from_key(key)
    };
    
    match action {
        PlayerAction::Pause => {
            ctx.pause();
            false
        }
        _ => {
            if let Some(game) = &mut ctx.game {
                game.handle_action(action);
            }
            false
        }
    }
}
