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

//! Theme and branding configuration for Erebor.
//!
//! This module provides Lord of the Rings themed content including the
//! ASCII art logo and menu items with Middle-earth flavor text.

use erebor_engine::{MenuAction, MenuItem};

/// Returns the ASCII art logo for Erebor (Lord of the Rings / Dwarf style)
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

/// Creates main menu items with Lord of the Rings theming
pub fn create_main_menu_items() -> Vec<MenuItem> {
    vec![
        MenuItem::new("Embark on a Journey", MenuAction::NewGame),
        MenuItem::new("Abandon All Hope", MenuAction::Quit),
    ]
}

/// Creates pause menu items with Lord of the Rings theming
pub fn create_pause_menu_items() -> Vec<MenuItem> {
    vec![
        MenuItem::new("Venture Forth", MenuAction::Resume),
        MenuItem::new("Return to the Secret Door", MenuAction::Restart),
        MenuItem::new("Fly, You Fools!", MenuAction::Quit),
    ]
}
