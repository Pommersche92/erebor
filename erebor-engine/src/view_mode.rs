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

//! View mode and direction handling.
//!
//! This module defines the view modes (top-down vs first-person) and
//! cardinal directions for first-person camera orientation.

use serde::{Deserialize, Serialize};

/// The rendering view mode for the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ViewMode {
    /// Classic top-down 2D roguelike view
    TopDown,
    /// First-person raycasting 2.5D view
    FirstPerson,
}

/// Cardinal direction for camera orientation in first-person view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Direction {
    /// Facing north (up)
    North,
    /// Facing east (right)
    East,
    /// Facing south (down)
    South,
    /// Facing west (left)
    West,
}

impl Direction {
    /// Rotates the direction 90 degrees clockwise (right).
    pub fn rotate_right(self) -> Self {
        match self {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        }
    }

    /// Rotates the direction 90 degrees counter-clockwise (left).
    pub fn rotate_left(self) -> Self {
        match self {
            Direction::North => Direction::West,
            Direction::West => Direction::South,
            Direction::South => Direction::East,
            Direction::East => Direction::North,
        }
    }

    /// Returns the forward direction vector (dx, dy).
    pub fn to_vector(self) -> (i32, i32) {
        match self {
            Direction::North => (0, -1),
            Direction::East => (1, 0),
            Direction::South => (0, 1),
            Direction::West => (-1, 0),
        }
    }

    /// Returns the right direction vector (dx, dy).
    pub fn right_vector(self) -> (i32, i32) {
        self.rotate_right().to_vector()
    }

    /// Returns the left direction vector (dx, dy).
    pub fn left_vector(self) -> (i32, i32) {
        self.rotate_left().to_vector()
    }
}
