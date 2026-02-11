mod event_handler;
mod game_loop;
mod terminal;
mod theme;

use erebor_engine::GameContext;
use std::io;

fn main() -> Result<(), io::Error> {
    // Terminal initialisieren
    let mut terminal = terminal::setup_terminal()?;

    // Game Context mit Theming erstellen
    let logo = theme::get_logo();
    let main_menu_items = theme::create_main_menu_items();
    let pause_menu_items = theme::create_pause_menu_items();
    let mut game_context = GameContext::new(main_menu_items, pause_menu_items, logo);

    // Spielschleife ausführen
    let result = game_loop::run(&mut terminal, &mut game_context);

    // Terminal-Zustand wiederherstellen
    terminal::restore_terminal(&mut terminal)?;

    result
}
