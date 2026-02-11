# Erebor Engine

A complete, reusable engine for turn-based roguelike games in Rust.

## Overview

Erebor Engine is a comprehensive roguelike engine that provides all necessary components for developing turn-based roguelike games, including UI rendering with ratatui and a flexible menu system.

### Features

- **Entity Management**: Flexible entity system for players, monsters and items
- **Map Generation**: Procedural dungeon generator with rooms and corridors
- **Combat System**: Configurable turn-based combat system
- **Turn Management**: State machine for turn management
- **FOV (Field of View)**: Field of view calculation with shadowcasting
- **Position Utilities**: Distance calculations (euclidean, Manhattan)
- **Input System**: Action-based input handling with keyboard mapping
- **UI Rendering**: Complete ratatui-based UI with multiple panels and menus
- **Menu System**: Flexible menu system with navigation and thematic customization
- **Game Logic**: Complete game state management with menu integration

## Modules

### `entity`
Defines entities with properties like position, appearance, and combat stats.

```rust
use erebor_engine::{Entity, EntityType, CombatStats, Position};

let player = Entity::new(
    0,
    "Hero".to_string(),
    Position::new(10, 10),
    '@',
    EntityType::Player,
    true,
).with_stats(CombatStats::new(30, 5, 2));
```

### `map`
Map generation and management with various tile types.

```rust
use erebor_engine::Map;

// Generate a procedural dungeon
let map = Map::generate_dungeon(80, 50, 20);
```

### `combat`
Combat system with damage calculation.

```rust
use erebor_engine::resolve_combat;

if let Some(result) = resolve_combat(&mut attacker, &mut defender) {
    println!("{} dealt {} damage to {}",
        result.attacker_name,
        result.damage,
        result.defender_name);
}
```

### `turn`
Turn-based game control.

```rust
use erebor_engine::TurnManager;

let mut turn_manager = TurnManager::new();
turn_manager.next_turn();
```

### `fov`
Field of view calculation using shadowcasting algorithm.

```rust
use erebor_engine::{calculate_fov, Map, Position};

let visible = calculate_fov(&map, Position::new(10, 10), 8);
```

### `input`
Action-based input system for keyboard input.

```rust
use erebor_engine::{PlayerAction, Game};
use crossterm::event::{KeyEvent, KeyCode};

let key = KeyEvent::from(KeyCode::Char('w'));
let action = PlayerAction::from_key(key);
let mut game = Game::new();
game.handle_action(action);
```

### `menu`
Flexible menu system with navigation.

```rust
use erebor_engine::{Menu, MenuItem, MenuAction};

let items = vec![
    MenuItem::new("New Game", MenuAction::NewGame),
    MenuItem::new("Quit", MenuAction::Quit),
];
let mut menu = Menu::new(items);
menu.move_down();
```

### `ui`
Complete UI rendering with ratatui.

```rust
use erebor_engine::{Game, render_ui};

let game = Game::new();
terminal.draw(|f| render_ui(f, &game))?;
```

### `game`
Complete game state management.

```rust
use erebor_engine::{Game, PlayerAction};

let mut game = Game::new();
game.handle_action(PlayerAction::Move(0, -1)); // Move up
game.process_turn();
```

## Usage Example

```rust
use erebor_engine::{Game, GameContext, MenuItem, MenuAction, PlayerAction};

// Create menu items with your theme
let menu_items = vec![
    MenuItem::new("Start Adventure", MenuAction::NewGame),
    MenuItem::new("Exit", MenuAction::Quit),
];

// Create game context
let mut ctx = GameContext::new(menu_items, pause_items, logo);

// In your game loop
loop {
    let action = get_player_input();
    
    match ctx.state {
        GameState::Playing => {
            if let Some(game) = &mut ctx.game {
                game.handle_action(action);
            }
        }
        // Handle other states...
        _ => {}
    }
}
```

## Architecture

The engine follows a clean separation of concerns:

- **Core Logic** (`entity`, `map`, `combat`, `turn`, `fov`, `position`): Game mechanics independent of UI
- **Input/Output** (`input`, `ui`, `menu`): User interaction and rendering
- **Game State** (`game`): Ties everything together

This makes it easy to:
- Test game logic without UI
- Replace the UI system (e.g., use a different framework instead of ratatui)
- Reuse the engine for different roguelike games

## Example Projects

- **erebor**: A Lord of the Rings themed roguelike game using this engine

## License

Licensed under the GNU General Public License v2.0 - see the [LICENSE](LICENSE) file for details.
