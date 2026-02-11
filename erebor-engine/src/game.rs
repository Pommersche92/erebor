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

//! Main game logic and state management.
//!
//! This module contains the core game logic, including the game context for menu management,
//! the main game state with map, entities, and turn management, and all gameplay mechanics
//! such as player movement, combat, monster AI, and field of view updates.

use crate::{
    calculate_fov, resolve_combat, CombatStats, Direction, Entity, EntityType, GameState, Map,
    Menu, MenuAction, MenuItem, PlayerAction, Position, TurnManager, TurnState, ViewMode,
};
use rand::Rng;
use std::collections::HashSet;

/// The overall game context managing menus and game state.
///
/// This structure handles the top-level game flow, including main menu,
/// pause menu, and the active game instance.
pub struct GameContext {
    /// Current game state (main menu, playing, or paused)
    pub state: GameState,
    /// Optional active game instance
    pub game: Option<Game>,
    /// Main menu configuration
    pub main_menu: Menu,
    /// Pause menu configuration
    pub pause_menu: Menu,
    /// ASCII art logo for menus
    pub logo: Vec<String>,
}

impl GameContext {
    /// Creates a new game context with the specified menus and logo.
    ///
    /// # Arguments
    ///
    /// * `main_menu_items` - Items for the main menu
    /// * `pause_menu_items` - Items for the pause menu
    /// * `logo` - ASCII art lines to display in menus
    ///
    /// # Returns
    ///
    /// A new game context in the main menu state
    pub fn new(
        main_menu_items: Vec<MenuItem>,
        pause_menu_items: Vec<MenuItem>,
        logo: Vec<String>,
    ) -> Self {
        Self {
            state: GameState::MainMenu,
            game: None,
            main_menu: Menu::new(main_menu_items),
            pause_menu: Menu::new(pause_menu_items),
            logo,
        }
    }

    /// Starts a new game.
    pub fn new_game(&mut self) {
        self.game = Some(Game::new());
        self.state = GameState::Playing;
    }

    /// Pauses the current game.
    pub fn pause(&mut self) {
        if self.state == GameState::Playing {
            self.state = GameState::Paused;
            self.pause_menu.selected_index = 0;
        }
    }

    /// Resumes from pause.
    pub fn resume(&mut self) {
        if self.state == GameState::Paused {
            self.state = GameState::Playing;
        }
    }

    /// Restarts the current game.
    pub fn restart(&mut self) {
        self.game = Some(Game::new());
        self.state = GameState::Playing;
    }

    /// Handles a menu action and returns whether to quit.
    ///
    /// # Arguments
    ///
    /// * `action` - The menu action to handle
    ///
    /// # Returns
    ///
    /// `true` if the game should quit, `false` otherwise
    pub fn handle_menu_action(&mut self, action: &MenuAction) -> bool {
        match action {
            MenuAction::NewGame => {
                self.new_game();
                false
            }
            MenuAction::Continue => {
                if self.game.is_some() {
                    self.resume();
                }
                false
            }
            MenuAction::Resume => {
                self.resume();
                false
            }
            MenuAction::Restart => {
                self.restart();
                false
            }
            MenuAction::Quit => true,
            MenuAction::Custom(_) => false,
        }
    }
}

/// The main game state containing map, entities, and game progression.
///
/// This structure manages the active game session, including the dungeon map,
/// player character, monsters, items, turn management, message log, quests,
/// inventory, and field of view.
pub struct Game {
    /// The dungeon map
    pub map: Map,
    /// The player entity
    pub player: Entity,
    /// List of monsters in the dungeon
    pub monsters: Vec<Entity>,
    /// List of items in the dungeon
    pub items: Vec<Entity>,
    /// Turn management system
    pub turn_manager: TurnManager,
    /// Combat and event message log
    pub message_log: Vec<String>,
    /// Active quests
    pub quests: Vec<String>,
    /// Player inventory items
    pub inventory: Vec<String>,
    /// Player equipped items
    pub equipment: Vec<String>,
    /// Currently visible tile positions
    pub visible_tiles: HashSet<Position>,
    /// Current view mode (top-down or first-person)
    pub view_mode: ViewMode,
    /// Camera direction (for first-person view)
    pub camera_direction: Direction,
    /// Next available entity ID
    next_entity_id: usize,
}

impl Game {
    /// Creates a new game with a generated dungeon, player, and monsters.
    ///
    /// # Returns
    ///
    /// A fully initialized game ready to play
    pub fn new() -> Self {
        let map = Map::generate_dungeon(80, 45, 25);

        // Create player
        let player_pos = map
            .get_random_walkable_position()
            .unwrap_or(Position::new(40, 22));
        let player = Entity::new(
            0,
            "Player".to_string(),
            player_pos,
            '@',
            EntityType::Player,
            true,
        )
        .with_stats(CombatStats::new(30, 5, 2));

        let mut game = Self {
            map,
            player,
            monsters: Vec::new(),
            items: Vec::new(),
            turn_manager: TurnManager::new(),
            message_log: vec!["Welcome to Erebor!".to_string()],
            quests: vec![
                "Explore the dungeon".to_string(),
                "Defeat monsters".to_string(),
            ],
            inventory: vec!["Healing Potion".to_string(), "Gold Ring".to_string()],
            equipment: vec![
                "Helm: Iron Helmet".to_string(),
                "Armor: Leather Armor".to_string(),
                "Weapon: Sword".to_string(),
                "Shield: Wooden Shield".to_string(),
            ],
            visible_tiles: HashSet::new(),
            view_mode: ViewMode::TopDown,
            camera_direction: Direction::North,
            next_entity_id: 1,
        };

        // Spawn monsters
        game.spawn_monsters(8);

        // Calculate initial FOV
        game.update_fov();

        game
    }

    /// Spawns a number of random monsters throughout the dungeon.
    ///
    /// Monsters are placed at random walkable positions, avoiding positions
    /// too close to the player (within 5 tiles).
    ///
    /// # Arguments
    ///
    /// * `count` - Number of monsters to spawn
    fn spawn_monsters(&mut self, count: usize) {
        let mut rng = rand::thread_rng();
        let monster_types = [
            ("Goblin", 'g', 10, 3, 1, vec![
                "  ^-^  ".to_string(),
                " /o o\\ ".to_string(),
                "  | |  ".to_string(),
                " /___\\ ".to_string(),
            ]),
            ("Orc", 'o', 16, 4, 2, vec![
                "  _|_  ".to_string(),
                " (O O) ".to_string(),
                "  |-|  ".to_string(),
                " /   \\ ".to_string(),
            ]),
            ("Troll", 'T', 25, 6, 3, vec![
                " /|||\\  ".to_string(),
                "( 0 0 ) ".to_string(),
                " | W |  ".to_string(),
                "/|   |\\ ".to_string(),
            ]),
        ];

        for _ in 0..count {
            if let Some(pos) = self.map.get_random_walkable_position() {
                // Don't spawn too close to the player
                if pos.distance_to(&self.player.position) > 5.0 {
                    let (name, glyph, hp, atk, def, ascii_art) =
                        &monster_types[rng.gen_range(0..monster_types.len())];
                    let monster = Entity::new(
                        self.next_entity_id,
                        name.to_string(),
                        pos,
                        *glyph,
                        EntityType::Monster,
                        true,
                    )
                    .with_stats(CombatStats::new(*hp, *atk, *def))
                    .with_ascii_art_3d(ascii_art.clone());

                    self.monsters.push(monster);
                    self.next_entity_id += 1;
                }
            }
        }
    }

    /// Handles a player action and processes the resulting turn.
    ///
    /// # Arguments
    ///
    /// * `action` - The player action to handle
    ///
    /// # Returns
    ///
    /// `true` if the action was valid and processed, `false` otherwise
    pub fn handle_action(&mut self, action: PlayerAction) -> bool {
        match action {
            PlayerAction::Move(dx, dy) => {
                if self.turn_manager.state == TurnState::AwaitingInput {
                    let moved = self.move_player(dx, dy);
                    if moved {
                        self.turn_manager.next_turn();
                        self.process_turn();
                    }
                    moved
                } else {
                    false
                }
            }
            PlayerAction::Wait => {
                if self.turn_manager.state == TurnState::AwaitingInput {
                    self.turn_manager.next_turn();
                    self.process_turn();
                    true
                } else {
                    false
                }
            }
            PlayerAction::RotateLeft => {
                self.camera_direction = self.camera_direction.rotate_left();
                true
            }
            PlayerAction::RotateRight => {
                self.camera_direction = self.camera_direction.rotate_right();
                true
            }
            PlayerAction::ToggleView => {
                self.view_mode = match self.view_mode {
                    ViewMode::TopDown => ViewMode::FirstPerson,
                    ViewMode::FirstPerson => ViewMode::TopDown,
                };
                self.add_message(format!(
                    "Switched to {} view",
                    match self.view_mode {
                        ViewMode::TopDown => "top-down",
                        ViewMode::FirstPerson => "first-person",
                    }
                ));
                true
            }
            _ => false,
        }
    }

    /// Attempts to move the player in the given direction.
    ///
    /// This checks if the target tile is walkable and if there's a monster there.
    /// If a monster is present, combat is initiated instead of moving.
    /// In first-person mode, movement is relative to camera direction.
    ///
    /// # Arguments
    ///
    /// * `dx` - Change in x-coordinate (-1, 0, or 1)
    /// * `dy` - Change in y-coordinate (-1, 0, or 1)
    ///
    /// # Returns
    ///
    /// `true` if the action was valid (moved or attacked), `false` if blocked
    fn move_player(&mut self, dx: i32, dy: i32) -> bool {
        // Transform movement based on view mode and camera direction
        let (actual_dx, actual_dy) = if self.view_mode == ViewMode::FirstPerson {
            // In first-person mode, interpret movement relative to camera direction
            // dx < 0: strafe left, dx > 0: strafe right
            // dy < 0: move forward, dy > 0: move backward
            let forward = self.camera_direction.to_vector();
            let right = self.camera_direction.right_vector();
            
            // dy is negative for forward, so we negate it to get the correct direction
            (
                -dy * forward.0 + dx * right.0,
                -dy * forward.1 + dx * right.1,
            )
        } else {
            (dx, dy)
        };
        
        let new_pos = Position::new(
            self.player.position.x + actual_dx,
            self.player.position.y + actual_dy,
        );

        // Check if tile is walkable
        if !self.map.is_walkable(new_pos) {
            return false;
        }

        // Check for monster at target location
        if let Some(monster_idx) = self
            .monsters
            .iter()
            .position(|m| m.position == new_pos && m.is_alive())
        {
            // Attack!
            if let Some(result) =
                resolve_combat(&mut self.player, &mut self.monsters[monster_idx])
            {
                let msg = if result.defender_killed {
                    format!(
                        "{} defeats {}! ({} damage)",
                        result.attacker_name, result.defender_name, result.damage
                    )
                } else {
                    format!(
                        "{} attacks {}! ({} damage)",
                        result.attacker_name, result.defender_name, result.damage
                    )
                };
                self.add_message(msg);
            }
            return true;
        }

        // Movement
        self.player.position = new_pos;
        self.update_fov();
        true
    }

    /// Processes turn states until returning to awaiting input.
    ///
    /// This cycles through PlayerTurn and MonsterTurn states, processing
    /// game logic for each until returning to AwaitingInput or GameOver.
    fn process_turn(&mut self) {
        // Process all turn states until we're back at AwaitingInput
        loop {
            match self.turn_manager.state {
                TurnState::PlayerTurn => {
                    self.turn_manager.next_turn();
                }
                TurnState::MonsterTurn => {
                    self.process_monster_turns();
                    self.turn_manager.next_turn();
                }
                TurnState::AwaitingInput | TurnState::GameOver => {
                    break;
                }
            }
        }
    }

    /// Processes AI for all living monsters.
    ///
    /// Monsters will move toward and attack the player if:
    /// - They are within range (10 tiles)
    /// - They are visible to the player (in FOV)
    /// - Adjacent monsters attack, distant monsters move closer
    fn process_monster_turns(&mut self) {
        for i in 0..self.monsters.len() {
            if !self.monsters[i].is_alive() {
                continue;
            }

            let monster_pos = self.monsters[i].position;
            let player_pos = self.player.position;
            let distance = monster_pos.distance_to(&player_pos);

            // Monster only moves if player is in range and visible
            if distance < 10.0 && self.visible_tiles.contains(&monster_pos) {
                // Adjacent to player? Attack!
                if distance <= 1.5 {
                    let mut monster = self.monsters[i].clone();
                    if let Some(result) = resolve_combat(&mut monster, &mut self.player) {
                        let msg = if result.defender_killed {
                            self.turn_manager.game_over();
                            format!("{} has defeated you! Game Over.", result.attacker_name)
                        } else {
                            format!(
                                "{} attacks you! ({} damage)",
                                result.attacker_name, result.damage
                            )
                        };
                        self.add_message(msg);
                    }
                    self.monsters[i] = monster;
                } else {
                    // Move monster toward player
                    let dx = (player_pos.x - monster_pos.x).signum();
                    let dy = (player_pos.y - monster_pos.y).signum();
                    let new_pos = Position::new(monster_pos.x + dx, monster_pos.y + dy);

                    if self.map.is_walkable(new_pos) {
                        // Check if position is free
                        let blocked = self
                            .monsters
                            .iter()
                            .enumerate()
                            .any(|(idx, m)| idx != i && m.position == new_pos && m.is_alive());

                        if !blocked && new_pos != player_pos {
                            self.monsters[i].position = new_pos;
                        }
                    }
                }
            }
        }
    }

    /// Updates the field of view from the player's position.
    ///
    /// Calculates visible tiles and marks them as revealed in the map.
    fn update_fov(&mut self) {
        self.visible_tiles = calculate_fov(&self.map, self.player.position, 8);

        // Update revealed tiles
        for pos in &self.visible_tiles {
            self.map.reveal(*pos);
        }
    }

    /// Adds a message to the message log.
    ///
    /// Keeps only the last 50 messages to prevent unbounded growth.
    ///
    /// # Arguments
    ///
    /// * `msg` - The message to add
    fn add_message(&mut self, msg: String) {
        self.message_log.push(msg);
        // Keep only the last 50 messages
        if self.message_log.len() > 50 {
            self.message_log.remove(0);
        }
    }

    /// Returns a list of monsters currently visible to the player.
    ///
    /// # Returns
    ///
    /// A vector of references to visible, living monsters
    pub fn get_visible_monsters(&self) -> Vec<&Entity> {
        self.monsters
            .iter()
            .filter(|m| m.is_alive() && self.visible_tiles.contains(&m.position))
            .collect()
    }
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}
