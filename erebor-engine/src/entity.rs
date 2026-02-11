use crate::Position;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EntityType {
    Player,
    Monster,
    Item,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    pub id: usize,
    pub name: String,
    pub position: Position,
    pub glyph: char,
    pub entity_type: EntityType,
    pub blocks_movement: bool,
    pub stats: Option<CombatStats>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CombatStats {
    pub max_hp: i32,
    pub hp: i32,
    pub attack: i32,
    pub defense: i32,
}

impl Entity {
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
            entity_type,
            blocks_movement,
            stats: None,
        }
    }

    pub fn with_stats(mut self, stats: CombatStats) -> Self {
        self.stats = Some(stats);
        self
    }

    pub fn is_alive(&self) -> bool {
        if let Some(stats) = &self.stats {
            stats.hp > 0
        } else {
            true
        }
    }
}

impl CombatStats {
    pub fn new(max_hp: i32, attack: i32, defense: i32) -> Self {
        Self {
            max_hp,
            hp: max_hp,
            attack,
            defense,
        }
    }
}
