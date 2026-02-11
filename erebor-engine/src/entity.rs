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

//! Entity system for game objects.
//!
//! This module defines the entity system used throughout the game, including
//! players, monsters, and items. Each entity has a position, visual representation,
//! type classification, and optional combat statistics.

use crate::Position;
use serde::{Deserialize, Serialize};

/// The type of an entity, determining its behavior and role in the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntityType {
    /// The player character
    Player,
    /// A hostile monster
    Monster,
    /// An item that can be picked up or used
    Item,
}

/// A game entity representing a player, monster, or item.
///
/// Entities are the primary game objects that exist in the world. They have
/// a position, visual representation (glyph), and optional combat statistics.
///
/// # Examples
///
/// ```
/// use erebor_engine::{Entity, EntityType, Position, CombatStats};
///
/// let player = Entity::new(
///     0,
///     "Hero".to_string(),
///     Position::new(10, 10),
///     '@',
///     EntityType::Player,
///     true
/// ).with_stats(CombatStats::new(30, 5, 2));
///
/// assert_eq!(player.name, "Hero");
/// assert!(player.is_alive());
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    /// Unique identifier for this entity
    pub id: usize,
    /// Display name of the entity
    pub name: String,
    /// Current position in the world
    pub position: Position,
    /// Character used to render the entity in 2D top-down view
    pub glyph: char,
    /// ASCII art for first-person 3D view (multi-line representation)
    pub ascii_art_3d: Vec<String>,
    /// Type classification of the entity
    pub entity_type: EntityType,
    /// Whether this entity blocks movement
    pub blocks_movement: bool,
    /// Optional combat statistics
    pub stats: Option<CombatStats>,
}

/// Combat statistics for entities that can engage in combat.
///
/// This includes hit points (HP), attack power, and defensive capability.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CombatStats {
    /// Maximum hit points
    pub max_hp: i32,
    /// Current hit points
    pub hp: i32,
    /// Attack power
    pub attack: i32,
    /// Defensive capability
    pub defense: i32,
}

impl Entity {
    /// Creates a new entity with the specified properties.
    ///
    /// # Arguments
    ///
    /// * `id` - Unique identifier for the entity
    /// * `name` - Display name
    /// * `position` - Starting position
    /// * `glyph` - Character to render the entity in 2D view
    /// * `entity_type` - Type classification
    /// * `blocks_movement` - Whether the entity blocks movement
    ///
    /// # Returns
    ///
    /// A new entity without combat stats or 3D art. Use `with_stats()` and `with_ascii_art_3d()` to add them.
    pub fn new(
        id: usize,
        name: String,
        position: Position,
        glyph: char,
        entity_type: EntityType,
        blocks_movement: bool,
    ) -> Self {
        Self {
            id,
            name,
            position,
            glyph,
            ascii_art_3d: Vec::new(),
            entity_type,
            blocks_movement,
            stats: None,
        }
    }
    
    /// Adds ASCII art for first-person 3D view to this entity.
    ///
    /// # Arguments
    ///
    /// * `ascii_art` - Multi-line ASCII art representation
    ///
    /// # Returns
    ///
    /// The entity with 3D ASCII art attached
    pub fn with_ascii_art_3d(mut self, ascii_art: Vec<String>) -> Self {
        self.ascii_art_3d = ascii_art;
        self
    }

    /// Adds combat statistics to this entity.
    ///
    /// # Arguments
    ///
    /// * `stats` - Combat statistics to add
    ///
    /// # Returns
    ///
    /// The entity with combat stats attached
    ///
    /// # Examples
    ///
    /// ```
    /// use erebor_engine::{Entity, EntityType, Position, CombatStats};
    ///
    /// let goblin = Entity::new(
    ///     1,
    ///     "Goblin".to_string(),
    ///     Position::new(5, 5),
    ///     'g',
    ///     EntityType::Monster,
    ///     true
    /// ).with_stats(CombatStats::new(10, 3, 1));
    /// ```
    pub fn with_stats(mut self, stats: CombatStats) -> Self {
        self.stats = Some(stats);
        self
    }

    /// Checks if the entity is still alive.
    ///
    /// # Returns
    ///
    /// `true` if the entity has no stats (immortal) or has HP > 0, `false` otherwise
    pub fn is_alive(&self) -> bool {
        if let Some(stats) = &self.stats {
            stats.hp > 0
        } else {
            true
        }
    }
}

impl CombatStats {
    /// Creates new combat statistics with the specified values.
    ///
    /// # Arguments
    ///
    /// * `max_hp` - Maximum hit points (also sets current HP)
    /// * `attack` - Attack power
    /// * `defense` - Defensive capability
    ///
    /// # Returns
    ///
    /// New combat stats with HP set to max
    ///
    /// # Examples
    ///
    /// ```
    /// use erebor_engine::CombatStats;
    ///
    /// let stats = CombatStats::new(20, 4, 2);
    /// assert_eq!(stats.hp, 20);
    /// assert_eq!(stats.max_hp, 20);
    /// ```
    pub fn new(max_hp: i32, attack: i32, defense: i32) -> Self {
        Self {
            max_hp,
            hp: max_hp,
            attack,
            defense,
        }
    }
}
