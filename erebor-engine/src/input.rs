use crossterm::event::{KeyCode, KeyEvent};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerAction {
    Move(i32, i32),
    Wait,
    Quit,
    Restart,
    Pause,
    MenuUp,
    MenuDown,
    MenuSelect,
    None,
}

impl PlayerAction {
    pub fn from_key(key: KeyEvent) -> Self {
        match key.code {
            // WASD-Steuerung (Hauptrichtungen)
            KeyCode::Char('w') | KeyCode::Char('W') => PlayerAction::Move(0, -1),
            KeyCode::Char('a') | KeyCode::Char('A') => PlayerAction::Move(-1, 0),
            KeyCode::Char('s') | KeyCode::Char('S') => PlayerAction::Move(0, 1),
            KeyCode::Char('d') | KeyCode::Char('D') => PlayerAction::Move(1, 0),
            
            // WASD-Diagonale
            KeyCode::Char('q') | KeyCode::Char('Q') => PlayerAction::Move(-1, -1),
            KeyCode::Char('e') | KeyCode::Char('E') => PlayerAction::Move(1, -1),
            KeyCode::Char('z') | KeyCode::Char('Z') => PlayerAction::Move(-1, 1),
            KeyCode::Char('c') | KeyCode::Char('C') => PlayerAction::Move(1, 1),
            
            // Sonstige
            KeyCode::Char('.') | KeyCode::Char(' ') => PlayerAction::Wait,
            KeyCode::Esc => PlayerAction::Pause,
            
            _ => PlayerAction::None,
        }
    }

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
