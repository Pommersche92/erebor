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

//! Turn-based game flow management.
//!
//! This module provides the turn management system that controls the flow of gameplay
//! in a turn-based manner, cycling between player input, player turn, monster turn,
//! and game over states.

use serde::{Deserialize, Serialize};

/// The current state of turn progression in the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TurnState {
    /// Waiting for player input
    AwaitingInput,
    /// Player is taking their turn
    PlayerTurn,
    /// Monsters are taking their turns
    MonsterTurn,
    /// Game has ended
    GameOver,
}

/// Manages the turn-based flow of the game.
///
/// The turn manager cycles through different states:
/// 1. AwaitingInput - waiting for player action
/// 2. PlayerTurn - processing player action
/// 3. MonsterTurn - processing monster actions
/// 4. Back to AwaitingInput (incrementing turn count)
///
/// # Examples
///
/// ```
/// use erebor_engine::{TurnManager, TurnState};
///
/// let mut tm = TurnManager::new();
/// assert_eq!(tm.state, TurnState::AwaitingInput);
/// assert_eq!(tm.turn_count, 0);
///
/// tm.next_turn();
/// assert_eq!(tm.state, TurnState::PlayerTurn);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TurnManager {
    /// Current turn state
    pub state: TurnState,
    /// Number of completed turns
    pub turn_count: u32,
}

impl TurnManager {
    /// Creates a new turn manager in the awaiting input state.
    ///
    /// # Returns
    ///
    /// A new turn manager with turn count 0 and state AwaitingInput
    pub fn new() -> Self {
        Self {
            state: TurnState::AwaitingInput,
            turn_count: 0,
        }
    }

    /// Advances to the next turn state.
    ///
    /// The state progression is:
    /// - AwaitingInput → PlayerTurn
    /// - PlayerTurn → MonsterTurn
    /// - MonsterTurn → AwaitingInput (and increment turn_count)
    /// - GameOver → GameOver (stays in game over)
    pub fn next_turn(&mut self) {
        self.state = match self.state {
            TurnState::AwaitingInput => TurnState::PlayerTurn,
            TurnState::PlayerTurn => TurnState::MonsterTurn,
            TurnState::MonsterTurn => {
                self.turn_count += 1;
                TurnState::AwaitingInput
            }
            TurnState::GameOver => TurnState::GameOver,
        };
    }

    /// Sets the game state to game over.
    ///
    /// Once in game over state, the turn manager will not progress further.
    pub fn game_over(&mut self) {
        self.state = TurnState::GameOver;
    }
}

impl Default for TurnManager {
    fn default() -> Self {
        Self::new()
    }
}
