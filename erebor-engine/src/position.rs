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

//! 2D position representation and distance calculations.
//!
//! This module provides a simple 2D position structure with methods for calculating
//! both Euclidean and Manhattan distances between positions. Positions are used
//! throughout the game to track entity locations, map coordinates, and field of view.

use serde::{Deserialize, Serialize};

/// A 2D position with integer coordinates.
///
/// Positions use a coordinate system where (0, 0) is the top-left corner,
/// x increases to the right, and y increases downward.
///
/// # Examples
///
/// ```
/// use erebor_engine::Position;
///
/// let pos1 = Position::new(0, 0);
/// let pos2 = Position::new(3, 4);
/// assert_eq!(pos1.distance_to(&pos2), 5.0);
/// assert_eq!(pos1.manhattan_distance(&pos2), 7);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Position {
    /// The x-coordinate (horizontal)
    pub x: i32,
    /// The y-coordinate (vertical)
    pub y: i32,
}

impl Position {
    /// Creates a new position with the given coordinates.
    ///
    /// # Arguments
    ///
    /// * `x` - The x-coordinate
    /// * `y` - The y-coordinate
    ///
    /// # Examples
    ///
    /// ```
    /// use erebor_engine::Position;
    ///
    /// let pos = Position::new(10, 20);
    /// assert_eq!(pos.x, 10);
    /// assert_eq!(pos.y, 20);
    /// ```
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// Calculates the Euclidean distance to another position.
    ///
    /// This uses the standard distance formula: sqrt((x2-x1)² + (y2-y1)²)
    ///
    /// # Arguments
    ///
    /// * `other` - The position to calculate distance to
    ///
    /// # Returns
    ///
    /// The Euclidean distance as a floating-point number
    ///
    /// # Examples
    ///
    /// ```
    /// use erebor_engine::Position;
    ///
    /// let pos1 = Position::new(0, 0);
    /// let pos2 = Position::new(3, 4);
    /// assert_eq!(pos1.distance_to(&pos2), 5.0);
    /// ```
    pub fn distance_to(&self, other: &Position) -> f32 {
        let dx = (self.x - other.x) as f32;
        let dy = (self.y - other.y) as f32;
        (dx * dx + dy * dy).sqrt()
    }

    /// Calculates the Manhattan distance to another position.
    ///
    /// Manhattan distance is the sum of the absolute differences of coordinates,
    /// representing the distance when only horizontal and vertical movement is allowed.
    ///
    /// # Arguments
    ///
    /// * `other` - The position to calculate distance to
    ///
    /// # Returns
    ///
    /// The Manhattan distance as an integer
    ///
    /// # Examples
    ///
    /// ```
    /// use erebor_engine::Position;
    ///
    /// let pos1 = Position::new(0, 0);
    /// let pos2 = Position::new(3, 4);
    /// assert_eq!(pos1.manhattan_distance(&pos2), 7);
    /// ```
    pub fn manhattan_distance(&self, other: &Position) -> i32 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }
}
