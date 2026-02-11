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

//! Menu system for main menu and pause menu.
//!
//! This module provides a flexible menu system that supports navigation,
//! selection, and action handling for game menus.

use serde::{Deserialize, Serialize};

/// The current state of the game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameState {
    /// Displaying the main menu
    MainMenu,
    /// Actively playing the game
    Playing,
    /// Game is paused
    Paused,
}

/// A menu item with a display label and associated action.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MenuItem {
    /// Text to display for this menu item
    pub label: String,
    /// Action to execute when selected
    pub action: MenuAction,
}

/// Actions that can be triggered by menu selection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MenuAction {
    /// Start a new game
    NewGame,
    /// Continue the current game
    Continue,
    /// Restart the current game
    Restart,
    /// Resume from pause
    Resume,
    /// Quit the game
    Quit,
    /// Custom action with identifier
    Custom(String),
}

/// A navigable menu with selectable items.
///
/// # Examples
///
/// ```
/// use erebor_engine::{Menu, MenuItem, MenuAction};
///
/// let items = vec![
///     MenuItem::new("New Game", MenuAction::NewGame),
///     MenuItem::new("Quit", MenuAction::Quit),
/// ];
/// let mut menu = Menu::new(items);
///
/// menu.move_down();
/// assert_eq!(menu.selected_index, 1);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Menu {
    /// List of menu items
    pub items: Vec<MenuItem>,
    /// Index of currently selected item
    pub selected_index: usize,
}

impl Menu {
    /// Creates a new menu with the given items.
    ///
    /// # Arguments
    ///
    /// * `items` - Vector of menu items to display
    ///
    /// # Returns
    ///
    /// A new menu with the first item selected
    pub fn new(items: Vec<MenuItem>) -> Self {
        Self {
            items,
            selected_index: 0,
        }
    }

    /// Moves selection up, wrapping to the bottom if at the top.
    pub fn move_up(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        } else {
            self.selected_index = self.items.len() - 1;
        }
    }

    /// Moves selection down, wrapping to the top if at the bottom.
    pub fn move_down(&mut self) {
        if self.selected_index < self.items.len() - 1 {
            self.selected_index += 1;
        } else {
            self.selected_index = 0;
        }
    }

    /// Gets the action of the currently selected item.
    ///
    /// # Returns
    ///
    /// `Some(MenuAction)` if an item is selected, `None` if menu is empty
    pub fn get_selected_action(&self) -> Option<MenuAction> {
        self.items.get(self.selected_index).map(|item| item.action.clone())
    }
}

impl MenuItem {
    /// Creates a new menu item with a label and action.
    ///
    /// # Arguments
    ///
    /// * `label` - Text to display (anything convertible to String)
    /// * `action` - Action to execute when selected
    ///
    /// # Returns
    ///
    /// A new menu item
    pub fn new(label: impl Into<String>, action: MenuAction) -> Self {
        Self {
            label: label.into(),
            action,
        }
    }
}
