use crossterm::event::{Event, KeyEvent};
use erebor_engine::{GameContext, GameState, PlayerAction};

/// Verarbeitet Events und gibt zurück, ob das Spiel beendet werden soll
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

/// Verarbeitet Eingaben im Hauptmenü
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

/// Verarbeitet Eingaben im Pause-Menü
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

/// Verarbeitet Eingaben während des Spiels
fn handle_game_input(ctx: &mut GameContext, key: KeyEvent) -> bool {
    let action = PlayerAction::from_key(key);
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
