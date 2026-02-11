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

//! Combat system for entity battles.
//!
//! This module implements the combat resolution system, which calculates
//! damage based on attacker and defender statistics with a random variance
//! component.

use crate::Entity;
use rand::Rng;

/// The result of a combat interaction between two entities.
///
/// Contains information about the attacker, defender, damage dealt,
/// and whether the defender was killed.
#[derive(Debug, Clone)]
pub struct CombatResult {
    /// Name of the attacking entity
    pub attacker_name: String,
    /// Name of the defending entity
    pub defender_name: String,
    /// Amount of damage dealt
    pub damage: i32,
    /// Whether the defender was killed in this attack
    pub defender_killed: bool,
}

/// Resolves combat between an attacker and defender.
///
/// The combat system uses a simple formula: (Attack - Defense + Random Variance),
/// with a minimum damage of 1. The defender's HP is reduced by the damage amount,
/// and if HP reaches 0 or below, the defender is marked as killed.
///
/// # Arguments
///
/// * `attacker` - The attacking entity (mutable to allow for potential future effects)
/// * `defender` - The defending entity (modified by reducing HP)
///
/// # Returns
///
/// `Some(CombatResult)` if both entities have combat stats, `None` otherwise
///
/// # Examples
///
/// ```
/// use erebor_engine::{Entity, EntityType, Position, CombatStats, resolve_combat};
///
/// let mut attacker = Entity::new(
///     0,
///     "Warrior".to_string(),
///     Position::new(0, 0),
///     '@',
///     EntityType::Player,
///     true
/// ).with_stats(CombatStats::new(30, 5, 2));
///
/// let mut defender = Entity::new(
///     1,
///     "Goblin".to_string(),
///     Position::new(1, 0),
///     'g',
///     EntityType::Monster,
///     true
/// ).with_stats(CombatStats::new(10, 3, 1));
///
/// if let Some(result) = resolve_combat(&mut attacker, &mut defender) {
///     println!("{} dealt {} damage to {}", 
///         result.attacker_name, result.damage, result.defender_name);
/// }
/// ```
pub fn resolve_combat(attacker: &mut Entity, defender: &mut Entity) -> Option<CombatResult> {
    if let (Some(atk_stats), Some(def_stats)) = (&attacker.stats, &mut defender.stats) {
        let mut rng = rand::thread_rng();
        
        // Simple combat mechanics: Attack - Defense + Random Component
        let base_damage = atk_stats.attack - def_stats.defense;
        let variance = rng.gen_range(-2..=2);
        let damage = (base_damage + variance).max(1);

        def_stats.hp -= damage;
        let defender_killed = def_stats.hp <= 0;

        Some(CombatResult {
            attacker_name: attacker.name.clone(),
            defender_name: defender.name.clone(),
            damage,
            defender_killed,
        })
    } else {
        None
    }
}
