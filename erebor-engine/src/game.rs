use crate::{
    calculate_fov, resolve_combat, CombatStats, Entity, EntityType, GameState, Map, Menu,
    MenuAction, MenuItem, PlayerAction, Position, TurnManager, TurnState,
};
use rand::Rng;
use std::collections::HashSet;

pub struct GameContext {
    pub state: GameState,
    pub game: Option<Game>,
    pub main_menu: Menu,
    pub pause_menu: Menu,
    pub logo: Vec<String>,
}

impl GameContext {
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

    pub fn new_game(&mut self) {
        self.game = Some(Game::new());
        self.state = GameState::Playing;
    }

    pub fn pause(&mut self) {
        if self.state == GameState::Playing {
            self.state = GameState::Paused;
            self.pause_menu.selected_index = 0;
        }
    }

    pub fn resume(&mut self) {
        if self.state == GameState::Paused {
            self.state = GameState::Playing;
        }
    }

    pub fn restart(&mut self) {
        self.game = Some(Game::new());
        self.state = GameState::Playing;
    }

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

pub struct Game {
    pub map: Map,
    pub player: Entity,
    pub monsters: Vec<Entity>,
    pub items: Vec<Entity>,
    pub turn_manager: TurnManager,
    pub message_log: Vec<String>,
    pub quests: Vec<String>,
    pub inventory: Vec<String>,
    pub visible_tiles: HashSet<Position>,
    next_entity_id: usize,
}

impl Game {
    pub fn new() -> Self {
        let map = Map::generate_dungeon(80, 45, 25);

        // Spieler erstellen
        let player_pos = map
            .get_random_walkable_position()
            .unwrap_or(Position::new(40, 22));
        let player = Entity::new(
            0,
            "Spieler".to_string(),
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
            message_log: vec!["Willkommen in Erebor!".to_string()],
            quests: vec![
                "Erkunde den Dungeon".to_string(),
                "Besiege Monster".to_string(),
            ],
            inventory: vec!["Schwert".to_string(), "Heiltrank".to_string()],
            visible_tiles: HashSet::new(),
            next_entity_id: 1,
        };

        // Monster spawnen
        game.spawn_monsters(8);

        // Initiales FOV berechnen
        game.update_fov();

        game
    }

    fn spawn_monsters(&mut self, count: usize) {
        let mut rng = rand::thread_rng();
        let monster_types = [
            ("Goblin", 'g', 10, 3, 1),
            ("Ork", 'o', 16, 4, 2),
            ("Troll", 'T', 25, 6, 3),
        ];

        for _ in 0..count {
            if let Some(pos) = self.map.get_random_walkable_position() {
                // Nicht zu nah am Spieler spawnen
                if pos.distance_to(&self.player.position) > 5.0 {
                    let (name, glyph, hp, atk, def) =
                        monster_types[rng.gen_range(0..monster_types.len())];
                    let monster = Entity::new(
                        self.next_entity_id,
                        name.to_string(),
                        pos,
                        glyph,
                        EntityType::Monster,
                        true,
                    )
                    .with_stats(CombatStats::new(hp, atk, def));

                    self.monsters.push(monster);
                    self.next_entity_id += 1;
                }
            }
        }
    }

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
            _ => false,
        }
    }

    fn move_player(&mut self, dx: i32, dy: i32) -> bool {
        let new_pos = Position::new(self.player.position.x + dx, self.player.position.y + dy);

        // Prüfe ob Tile begehbar ist
        if !self.map.is_walkable(new_pos) {
            return false;
        }

        // Prüfe auf Monster am Zielort
        if let Some(monster_idx) = self
            .monsters
            .iter()
            .position(|m| m.position == new_pos && m.is_alive())
        {
            // Angriff!
            if let Some(result) =
                resolve_combat(&mut self.player, &mut self.monsters[monster_idx])
            {
                let msg = if result.defender_killed {
                    format!(
                        "{} besiegt {}! ({} Schaden)",
                        result.attacker_name, result.defender_name, result.damage
                    )
                } else {
                    format!(
                        "{} greift {} an! ({} Schaden)",
                        result.attacker_name, result.defender_name, result.damage
                    )
                };
                self.add_message(msg);
            }
            return true;
        }

        // Bewegung
        self.player.position = new_pos;
        self.update_fov();
        true
    }

    fn process_turn(&mut self) {
        // Verarbeite alle Turn-States bis wir wieder bei AwaitingInput sind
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

    fn process_monster_turns(&mut self) {
        for i in 0..self.monsters.len() {
            if !self.monsters[i].is_alive() {
                continue;
            }

            let monster_pos = self.monsters[i].position;
            let player_pos = self.player.position;
            let distance = monster_pos.distance_to(&player_pos);

            // Monster bewegt sich nur, wenn Spieler in Reichweite und sichtbar ist
            if distance < 10.0 && self.visible_tiles.contains(&monster_pos) {
                // Neben dem Spieler? Angreifen!
                if distance <= 1.5 {
                    let mut monster = self.monsters[i].clone();
                    if let Some(result) = resolve_combat(&mut monster, &mut self.player) {
                        let msg = if result.defender_killed {
                            self.turn_manager.game_over();
                            format!("{} hat dich besiegt! Game Over.", result.attacker_name)
                        } else {
                            format!(
                                "{} greift dich an! ({} Schaden)",
                                result.attacker_name, result.damage
                            )
                        };
                        self.add_message(msg);
                    }
                    self.monsters[i] = monster;
                } else {
                    // Bewege Monster zum Spieler
                    let dx = (player_pos.x - monster_pos.x).signum();
                    let dy = (player_pos.y - monster_pos.y).signum();
                    let new_pos = Position::new(monster_pos.x + dx, monster_pos.y + dy);

                    if self.map.is_walkable(new_pos) {
                        // Prüfe ob Position frei ist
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

    fn update_fov(&mut self) {
        self.visible_tiles = calculate_fov(&self.map, self.player.position, 8);

        // Revealed tiles aktualisieren
        for pos in &self.visible_tiles {
            self.map.reveal(*pos);
        }
    }

    fn add_message(&mut self, msg: String) {
        self.message_log.push(msg);
        // Behalte nur die letzten 50 Nachrichten
        if self.message_log.len() > 50 {
            self.message_log.remove(0);
        }
    }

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
