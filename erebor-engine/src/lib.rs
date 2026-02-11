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

//! Erebor Engine - Core game engine for the Erebor roguelike game.
//!
//! This library provides all the core functionality for the Erebor roguelike game,
//! including map generation, entity management, combat system, field of view calculation,
//! turn management, user interface rendering, and game state management.
//!
//! # Modules
//!
//! - `entity`: Entity system for players, monsters, and items
//! - `map`: Dungeon map generation and tile management
//! - `position`: 2D position and distance calculations
//! - `combat`: Combat resolution system
//! - `turn`: Turn-based game flow management
//! - `fov`: Field of view (FOV) calculation using shadowcasting
//! - `input`: Player input handling and action mapping
//! - `ui`: User interface rendering with ratatui
//! - `game`: Main game logic and state management
//! - `menu`: Menu system for main menu and pause menu
//! - `view_mode`: View mode and direction handling for first-person view
//! - `raycaster`: Raycasting first-person renderer

pub mod entity;
pub mod map;
pub mod position;
pub mod combat;
pub mod turn;
pub mod fov;
pub mod input;
pub mod ui;
pub mod game;
pub mod menu;
pub mod view_mode;
pub mod raycaster;

pub use entity::*;
pub use map::*;
pub use position::*;
pub use view_mode::*;
pub use combat::*;
pub use turn::*;
pub use fov::*;
pub use input::*;
pub use ui::*;
pub use game::*;
pub use menu::*;
