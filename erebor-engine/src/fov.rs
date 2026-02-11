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

//! Field of view (FOV) calculation.
//!
//! This module provides field of view calculation using a simple raycasting algorithm.
//! The FOV determines which tiles are visible from a given position within a certain range,
//! taking into account walls and other opaque obstacles.

use crate::{Map, Position};
use std::collections::HashSet;

/// Calculates field of view using a simple raycasting algorithm.
///
/// This function casts rays in all 360 degrees from the origin position and traces
/// them until they hit an opaque tile or reach the maximum range. All tiles along
/// each ray are marked as visible until a blocking tile is encountered.
///
/// # Arguments
///
/// * `map` - The map to calculate FOV on
/// * `origin` - The position to calculate FOV from (typically the player)
/// * `range` - Maximum viewing distance in tiles
///
/// # Returns
///
/// A `HashSet` containing all visible positions
///
/// # Examples
///
/// ```
/// use erebor_engine::{Map, Position, calculate_fov};
///
/// let map = Map::new(50, 50);
/// let player_pos = Position::new(25, 25);
/// let visible = calculate_fov(&map, player_pos, 8);
///
/// assert!(visible.contains(&player_pos));
/// ```
pub fn calculate_fov(map: &Map, origin: Position, range: i32) -> HashSet<Position> {
    let mut visible = HashSet::new();
    visible.insert(origin);

    for i in 0..360 {
        let angle = (i as f32) * std::f32::consts::PI / 180.0;
        let mut blocked = false;

        for distance in 1..=range {
            if blocked {
                break;
            }

            let x = origin.x + (angle.cos() * distance as f32).round() as i32;
            let y = origin.y + (angle.sin() * distance as f32).round() as i32;
            let pos = Position::new(x, y);

            if !map.in_bounds(pos) {
                break;
            }

            visible.insert(pos);

            if !map.is_transparent(pos) {
                blocked = true;
            }
        }
    }

    visible
}
