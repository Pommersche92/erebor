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

//! Player input handling and action mapping.
//!
//! This module converts keyboard input into game actions, supporting both
//! WASD movement with diagonal controls (QEZC) and menu navigation.

use crossterm::event::{KeyCode, KeyEvent};
use serde::{Deserialize, Serialize};

/// Represents a player action in the game.
///
/// Actions can be movement, waiting, menu navigation, or game control.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerAction {
    /// Move in a direction (dx, dy)
    Move(i32, i32),
    /// Wait and skip turn
    Wait,
    /// Rotate camera left (counter-clockwise) in first-person view
    RotateLeft,
    /// Rotate camera right (clockwise) in first-person view
    RotateRight,
    /// Toggle between top-down and first-person view
    ToggleView,
    /// Quit the game
    Quit,
    /// Restart the current game
    Restart,
    /// Pause/resume the game
    Pause,
    /// Move menu selection up
    MenuUp,
    /// Move menu selection down
    MenuDown,
    /// Select current menu item
    MenuSelect,
    /// No action (invalid/unmapped key)
    None,
}

impl PlayerAction {
    /// Converts a keyboard event to a player action during top-down gameplay.
    ///
    /// # Key Mappings
    ///
    /// - WASD: Cardinal movement (up, left, down, right)
    /// - QEZC: Diagonal movement (NW, NE, SW, SE)
    /// - . or Space: Wait
    /// - Tab: Toggle view mode
    /// - Esc: Pause
    ///
    /// # Arguments
    ///
    /// * `key` - The keyboard event to convert
    ///
    /// # Returns
    ///
    /// The corresponding player action, or `PlayerAction::None` if unmapped
    pub fn from_key(key: KeyEvent) -> Self {
        match key.code {
            // WASD controls (cardinal directions)
            KeyCode::Char('w') | KeyCode::Char('W') => PlayerAction::Move(0, -1),
            KeyCode::Char('a') | KeyCode::Char('A') => PlayerAction::Move(-1, 0),
            KeyCode::Char('s') | KeyCode::Char('S') => PlayerAction::Move(0, 1),
            KeyCode::Char('d') | KeyCode::Char('D') => PlayerAction::Move(1, 0),
            
            // WASD diagonals
            KeyCode::Char('q') | KeyCode::Char('Q') => PlayerAction::Move(-1, -1),
            KeyCode::Char('e') | KeyCode::Char('E') => PlayerAction::Move(1, -1),
            KeyCode::Char('z') | KeyCode::Char('Z') => PlayerAction::Move(-1, 1),
            KeyCode::Char('c') | KeyCode::Char('C') => PlayerAction::Move(1, 1),
            
            // Other actions
            KeyCode::Char('.') | KeyCode::Char(' ') => PlayerAction::Wait,
            KeyCode::Tab => PlayerAction::ToggleView,
            KeyCode::Esc => PlayerAction::Pause,
            
            _ => PlayerAction::None,
        }
    }

    /// Converts a keyboard event to a player action during first-person gameplay.
    ///
    /// # Key Mappings
    ///
    /// - W: Move forward
    /// - A: Strafe left
    /// - S: Move backward
    /// - D: Strafe right
    /// - Q: Rotate left
    /// - E: Rotate right
    /// - . or Space: Wait
    /// - Tab: Toggle view mode
    /// - Esc: Pause
    ///
    /// # Arguments
    ///
    /// * `key` - The keyboard event to convert
    ///
    /// # Returns
    ///
    /// The corresponding player action, or `PlayerAction::None` if unmapped
    pub fn from_key_first_person(key: KeyEvent) -> Self {
        match key.code {
            // WASD controls (relative to camera)
            // Move will be interpreted based on camera direction in game logic
            KeyCode::Char('w') | KeyCode::Char('W') => PlayerAction::Move(0, -1), // Forward
            KeyCode::Char('a') | KeyCode::Char('A') => PlayerAction::Move(-1, 0), // Strafe left
            KeyCode::Char('s') | KeyCode::Char('S') => PlayerAction::Move(0, 1),  // Backward
            KeyCode::Char('d') | KeyCode::Char('D') => PlayerAction::Move(1, 0),  // Strafe right
            
            // Camera rotation
            KeyCode::Char('q') | KeyCode::Char('Q') => PlayerAction::RotateLeft,
            KeyCode::Char('e') | KeyCode::Char('E') => PlayerAction::RotateRight,
            
            // Other actions
            KeyCode::Char('.') | KeyCode::Char(' ') => PlayerAction::Wait,
            KeyCode::Tab => PlayerAction::ToggleView,
            KeyCode::Esc => PlayerAction::Pause,
            
            _ => PlayerAction::None,
        }
    }

    /// Converts a keyboard event to a menu action.
    ///
    /// # Key Mappings
    ///
    /// - Up/W: Move selection up
    /// - Down/S: Move selection down
    /// - Enter: Select item
    /// - Esc: Close menu
    ///
    /// # Arguments
    ///
    /// * `key` - The keyboard event to convert
    ///
    /// # Returns
    ///
    /// The corresponding menu action, or `PlayerAction::None` if unmapped
    pub fn from_key_menu(key: KeyEvent) -> Self {
        match key.code {
            KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('W') => PlayerAction::MenuUp,
            KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('S') => PlayerAction::MenuDown,
            KeyCode::Enter => PlayerAction::MenuSelect,
            KeyCode::Esc => PlayerAction::Pause,
            _ => PlayerAction::None,
        }
    }
}
