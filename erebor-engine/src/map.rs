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

//! Dungeon map generation and tile management.
//!
//! This module provides the map representation including tile types, map generation
//! with rooms and corridors, and various map query functions for pathfinding,
//! visibility, and tile manipulation.

use crate::Position;
use rand::Rng;
use serde::{Deserialize, Serialize};

/// A tile type representing different terrain features.
///
/// Each tile has properties determining whether it can be walked through
/// and whether it blocks line of sight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tile {
    /// An open floor tile that can be walked on
    Floor,
    /// A solid wall that blocks movement and sight
    Wall,
    /// A door that can be passed through
    Door,
    /// Stairs leading down to the next level
    StairsDown,
    /// Stairs leading up to the previous level
    StairsUp,
}

impl Tile {
    /// Returns whether this tile can be walked on.
    ///
    /// # Returns
    ///
    /// `true` for floor, doors, and stairs; `false` for walls
    pub fn is_walkable(&self) -> bool {
        matches!(self, Tile::Floor | Tile::Door | Tile::StairsDown | Tile::StairsUp)
    }

    /// Returns whether this tile allows line of sight.
    ///
    /// # Returns
    ///
    /// `true` for tiles you can see through; `false` for walls
    pub fn is_transparent(&self) -> bool {
        matches!(self, Tile::Floor | Tile::Door | Tile::StairsDown | Tile::StairsUp)
    }

    /// Returns the character used to render this tile.
    ///
    /// # Returns
    ///
    /// The glyph character for this tile type
    pub fn glyph(&self) -> char {
        match self {
            Tile::Floor => '.',
            Tile::Wall => '#',
            Tile::Door => '+',
            Tile::StairsDown => '>',
            Tile::StairsUp => '<',
        }
    }
}

/// A 2D grid-based map representing the game world.
///
/// The map stores tiles in a flat vector indexed by y * width + x.
/// It also tracks which tiles have been revealed (explored) by the player.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Map {
    /// Width of the map in tiles
    pub width: i32,
    /// Height of the map in tiles
    pub height: i32,
    /// Flat vector of tiles (y * width + x indexing)
    pub tiles: Vec<Tile>,
    /// Whether each tile has been revealed/explored
    pub revealed: Vec<bool>,
}

impl Map {
    /// Creates a new empty map filled with floor tiles.
    ///
    /// # Arguments
    ///
    /// * `width` - Width of the map in tiles
    /// * `height` - Height of the map in tiles
    ///
    /// # Returns
    ///
    /// A new map with all tiles set to Floor and none revealed
    pub fn new(width: i32, height: i32) -> Self {
        let size = (width * height) as usize;
        Self {
            width,
            height,
            tiles: vec![Tile::Floor; size],
            revealed: vec![false; size],
        }
    }

    /// Converts 2D coordinates to a flat array index.
    ///
    /// # Arguments
    ///
    /// * `x` - The x-coordinate
    /// * `y` - The y-coordinate
    ///
    /// # Returns
    ///
    /// The flat array index for the given coordinates
    pub fn idx(&self, x: i32, y: i32) -> usize {
        (y * self.width + x) as usize
    }

    /// Checks if a position is within map bounds.
    ///
    /// # Arguments
    ///
    /// * `pos` - The position to check
    ///
    /// # Returns
    ///
    /// `true` if the position is within bounds, `false` otherwise
    pub fn in_bounds(&self, pos: Position) -> bool {
        pos.x >= 0 && pos.x < self.width && pos.y >= 0 && pos.y < self.height
    }

    /// Gets the tile at a given position.
    ///
    /// # Arguments
    ///
    /// * `pos` - The position to query
    ///
    /// # Returns
    ///
    /// `Some(Tile)` if the position is in bounds, `None` otherwise
    pub fn get_tile(&self, pos: Position) -> Option<Tile> {
        if self.in_bounds(pos) {
            Some(self.tiles[self.idx(pos.x, pos.y)])
        } else {
            None
        }
    }

    /// Sets the tile at a given position.
    ///
    /// # Arguments
    ///
    /// * `pos` - The position to modify
    /// * `tile` - The new tile type
    pub fn set_tile(&mut self, pos: Position, tile: Tile) {
        if self.in_bounds(pos) {
            let idx = self.idx(pos.x, pos.y);
            self.tiles[idx] = tile;
        }
    }

    /// Checks if a position is walkable.
    ///
    /// # Arguments
    ///
    /// * `pos` - The position to check
    ///
    /// # Returns
    ///
    /// `true` if the tile exists and is walkable, `false` otherwise
    pub fn is_walkable(&self, pos: Position) -> bool {
        self.get_tile(pos).map_or(false, |t| t.is_walkable())
    }

    /// Checks if a position allows line of sight.
    ///
    /// # Arguments
    ///
    /// * `pos` - The position to check
    ///
    /// # Returns
    ///
    /// `true` if the tile exists and is transparent, `false` otherwise
    pub fn is_transparent(&self, pos: Position) -> bool {
        self.get_tile(pos).map_or(false, |t| t.is_transparent())
    }

    /// Marks a tile as revealed (explored by the player).
    ///
    /// # Arguments
    ///
    /// * `pos` - The position to reveal
    pub fn reveal(&mut self, pos: Position) {
        if self.in_bounds(pos) {
            let idx = self.idx(pos.x, pos.y);
            self.revealed[idx] = true;
        }
    }

    /// Checks if a tile has been revealed.
    ///
    /// # Arguments
    ///
    /// * `pos` - The position to check
    ///
    /// # Returns
    ///
    /// `true` if the tile has been revealed, `false` otherwise
    pub fn is_revealed(&self, pos: Position) -> bool {
        if self.in_bounds(pos) {
            self.revealed[self.idx(pos.x, pos.y)]
        } else {
            false
        }
    }

    /// Generates a dungeon map with rooms and corridors.
    ///
    /// This creates a procedurally generated dungeon using a rooms-and-corridors
    /// algorithm. Rooms are placed randomly without overlapping, and corridors
    /// connect adjacent rooms using L-shaped tunnels.
    ///
    /// # Arguments
    ///
    /// * `width` - Width of the map in tiles
    /// * `height` - Height of the map in tiles
    /// * `max_rooms` - Maximum number of rooms to attempt to place
    ///
    /// # Returns
    ///
    /// A new map with generated dungeon layout
    ///
    /// # Examples
    ///
    /// ```
    /// use erebor_engine::Map;
    ///
    /// let dungeon = Map::generate_dungeon(80, 45, 25);
    /// assert_eq!(dungeon.width, 80);
    /// assert_eq!(dungeon.height, 45);
    /// ```
    pub fn generate_dungeon(width: i32, height: i32, max_rooms: usize) -> Self {
        let mut map = Self::new(width, height);
        
        // Initialize with walls
        for tile in map.tiles.iter_mut() {
            *tile = Tile::Wall;
        }

        let mut rng = rand::thread_rng();
        let mut rooms = Vec::new();

        for _ in 0..max_rooms {
            let w = rng.gen_range(4..10);
            let h = rng.gen_range(4..8);
            let x = rng.gen_range(1..width - w - 1);
            let y = rng.gen_range(1..height - h - 1);

            let new_room = Rect::new(x, y, w, h);
            
            // Check for overlaps
            let mut ok = true;
            for room in rooms.iter() {
                if new_room.intersects(room) {
                    ok = false;
                    break;
                }
            }

            if ok {
                map.create_room(&new_room);

                if !rooms.is_empty() {
                    let prev_room = &rooms[rooms.len() - 1];
                    let (prev_x, prev_y) = prev_room.center();
                    let (new_x, new_y) = new_room.center();

                    if rng.gen_bool(0.5) {
                        map.create_horizontal_tunnel(prev_x, new_x, prev_y);
                        map.create_vertical_tunnel(prev_y, new_y, new_x);
                    } else {
                        map.create_vertical_tunnel(prev_y, new_y, prev_x);
                        map.create_horizontal_tunnel(prev_x, new_x, new_y);
                    }
                }

                rooms.push(new_room);
            }
        }

        map
    }

    /// Creates a rectangular room by setting tiles to floor.
    ///
    /// # Arguments
    ///
    /// * `room` - The rectangular area to carve out as a room
    fn create_room(&mut self, room: &Rect) {
        for y in (room.y1 + 1)..room.y2 {
            for x in (room.x1 + 1)..room.x2 {
                let idx = self.idx(x, y);
                self.tiles[idx] = Tile::Floor;
            }
        }
    }

    /// Creates a horizontal tunnel between two x-coordinates at a given y.
    ///
    /// # Arguments
    ///
    /// * `x1` - Starting x-coordinate
    /// * `x2` - Ending x-coordinate
    /// * `y` - The y-coordinate for the tunnel
    fn create_horizontal_tunnel(&mut self, x1: i32, x2: i32, y: i32) {
        for x in x1.min(x2)..=x1.max(x2) {
            let idx = self.idx(x, y);
            if idx < self.tiles.len() {
                self.tiles[idx] = Tile::Floor;
            }
        }
    }

    /// Creates a vertical tunnel between two y-coordinates at a given x.
    ///
    /// # Arguments
    ///
    /// * `y1` - Starting y-coordinate
    /// * `y2` - Ending y-coordinate
    /// * `x` - The x-coordinate for the tunnel
    fn create_vertical_tunnel(&mut self, y1: i32, y2: i32, x: i32) {
        for y in y1.min(y2)..=y1.max(y2) {
            let idx = self.idx(x, y);
            if idx < self.tiles.len() {
                self.tiles[idx] = Tile::Floor;
            }
        }
    }

    /// Finds a random walkable position on the map.
    ///
    /// Attempts up to 100 random positions before giving up.
    ///
    /// # Returns
    ///
    /// `Some(Position)` if a walkable position is found, `None` otherwise
    pub fn get_random_walkable_position(&self) -> Option<Position> {
        let mut rng = rand::thread_rng();
        for _ in 0..100 {
            let x = rng.gen_range(0..self.width);
            let y = rng.gen_range(0..self.height);
            let pos = Position::new(x, y);
            if self.is_walkable(pos) {
                return Some(pos);
            }
        }
        None
    }
}

/// A rectangular area used for room generation.
///
/// Coordinates are inclusive on the minimum side and exclusive on the maximum side.
#[derive(Debug, Clone, Copy)]
struct Rect {
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
}

impl Rect {
    /// Creates a new rectangle from position and dimensions.
    ///
    /// # Arguments
    ///
    /// * `x` - Left edge x-coordinate
    /// * `y` - Top edge y-coordinate
    /// * `w` - Width
    /// * `h` - Height
    fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self {
            x1: x,
            y1: y,
            x2: x + w,
            y2: y + h,
        }
    }

    /// Returns the center point of the rectangle.
    ///
    /// # Returns
    ///
    /// A tuple of (x, y) coordinates for the center
    fn center(&self) -> (i32, i32) {
        ((self.x1 + self.x2) / 2, (self.y1 + self.y2) / 2)
    }

    /// Checks if this rectangle overlaps with another.
    ///
    /// # Arguments
    ///
    /// * `other` - The rectangle to check against
    ///
    /// # Returns
    ///
    /// `true` if the rectangles overlap, `false` otherwise
    fn intersects(&self, other: &Rect) -> bool {
        self.x1 <= other.x2 && self.x2 >= other.x1 && self.y1 <= other.y2 && self.y2 >= other.y1
    }
}
