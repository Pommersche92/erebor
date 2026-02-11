use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TurnState {
    AwaitingInput,
    PlayerTurn,
    MonsterTurn,
    GameOver,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TurnManager {
    pub state: TurnState,
    pub turn_count: u32,
}

impl TurnManager {
    pub fn new() -> Self {
        Self {
            state: TurnState::AwaitingInput,
            turn_count: 0,
        }
    }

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

    pub fn game_over(&mut self) {
        self.state = TurnState::GameOver;
    }
}

impl Default for TurnManager {
    fn default() -> Self {
        Self::new()
    }
}
