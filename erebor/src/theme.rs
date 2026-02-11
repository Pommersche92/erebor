use erebor_engine::{MenuAction, MenuItem};

/// Gibt das ASCII-Art-Logo für Erebor zurück (Herr der Ringe / Zwergen-Stil)
pub fn get_logo() -> Vec<String> {
    vec![
        "███████╗██████╗ ███████╗██████╗  ██████╗ ██████╗ ".to_string(),
        "██╔════╝██╔══██╗██╔════╝██╔══██╗██╔═══██╗██╔══██╗".to_string(),
        "█████╗  ██████╔╝█████╗  ██████╔╝██║   ██║██████╔╝".to_string(),
        "██╔══╝  ██╔══██╗██╔══╝  ██╔══██╗██║   ██║██╔══██╗".to_string(),
        "███████╗██║  ██║███████╗██████╔╝╚██████╔╝██║  ██║".to_string(),
        "╚══════╝╚═╝  ╚═╝╚══════╝╚═════╝  ╚═════╝ ╚═╝  ╚═╝".to_string(),
        "                                                  ".to_string(),
        "    The Lonely Mountain - A Roguelike Journey    ".to_string(),
    ]
}

/// Erstellt die Hauptmenü-Items mit Herr-der-Ringe-Thematik
pub fn create_main_menu_items() -> Vec<MenuItem> {
    vec![
        MenuItem::new("Embark on a Journey", MenuAction::NewGame),
        MenuItem::new("Abandon All Hope", MenuAction::Quit),
    ]
}

/// Erstellt die Pause-Menü-Items mit Herr-der-Ringe-Thematik
pub fn create_pause_menu_items() -> Vec<MenuItem> {
    vec![
        MenuItem::new("Venture Forth", MenuAction::Resume),
        MenuItem::new("Return to the Secret Door", MenuAction::Restart),
        MenuItem::new("Fly, You Fools!", MenuAction::Quit),
    ]
}
