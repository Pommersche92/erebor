# Erebor Engine

Eine vollständige, wiederverwendbare Engine für rundenbasierte Roguelike-Spiele in Rust.

## Übersicht

Erebor Engine ist eine umfassende Roguelike-Engine, die alle notwendigen Komponenten für die Entwicklung von rundenbasierten Roguelike-Spielen bereitstellt, einschließlich UI-Rendering mit ratatui und einem flexiblen Menü-System.

### Features

- **Entitätenverwaltung**: Flexibles Entity-System für Spieler, Monster und Items
- **Kartengenerierung**: Prozeduraler Dungeon-Generator mit Räumen und Korridoren
- **Kampfsystem**: Konfigurierbares rundenbasiertes Kampfsystem
- **Rundenverwaltung**: State Machine für Turn-Management
- **FOV (Field of View)**: Sichtfeld-Berechnung mit Shadowcasting
- **Position-Utilities**: Distanzberechnungen (euklidisch, Manhattan)
- **Input-System**: Action-basiertes Input-Handling mit Tastatur-Mapping
- **UI-Rendering**: Vollständiges ratatui-basiertes UI mit mehreren Panels und Menüs
- **Menü-System**: Flexibles Menü-System mit Navigation und thematischer Anpassbarkeit
- **Spiellogik**: Komplettes Game-State-Management mit Menü-Integration

## Module

### `entity`
Definiert Entitäten mit Eigenschaften wie Position, Erscheinungsbild und Kampfwerten.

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
Kartengenerierung und -verwaltung mit verschiedenen Tile-Typen.

```rust
use erebor_engine::Map;

// Generiere einen prozeduralen Dungeon
let map = Map::generate_dungeon(80, 50, 20);
```

### `combat`
Kampfsystem mit Schadenberechnung.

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
Rundenbasierte Spielsteuerung.

```rust
use erebor_engine::TurnManager;

let mut turn_manager = TurnManager::new();
turn_manager.next_turn();
```

### `input`
Action-basiertes Input-System für Tastatureingaben.

```rust
use erebor_engine::{PlayerAction, Game};
use crossterm::event::{KeyEvent, KeyCode};

let key = KeyEvent::from(KeyCode::Char('h'));
let action = PlayerAction::from_key(key);
let mut game = Game::new();
game.handle_action(action);
```

### `ui`
Vollständiges UI-Rendering mit ratatui.

```rust
use erebor_engine::{Game, render_ui};

let game = Game::new();
terminal.draw(|f| render_ui(f, &game))?;
```

### `game`
Komplettes Spielzustands-Management.

```rust
use erebor_engine::Game;

let mut game = Game::new();
// Spiel läuft automatisch mit handle_action
```

### `menu`
Flexibles Menü-System mit Navigation.

```rust
use erebor_engine::{Menu, MenuItem, MenuAction, GameContext};

let logo = vec!["MY GAME".to_string()];

let main_menu_items = vec![
    MenuItem::new("Start Game", MenuAction::NewGame),
    MenuItem::new("Quit", MenuAction::Quit),
];

let pause_menu_items = vec![
    MenuItem::new("Resume", MenuAction::Resume),
    MenuItem::new("Restart", MenuAction::Restart),
    MenuItem::new("Quit", MenuAction::Quit),
];

let mut ctx = GameContext::new(main_menu_items, pause_menu_items, logo);
```

## Dependencies

- `rand` - Zufallszahlengenerierung
- `serde` - Serialisierung/Deserialisierung
- `ratatui` - Terminal-UI-Framework
- `crossterm` - Plattformübergreifende Terminal-Manipulation

## Verwendung

Füge diese Bibliothek zu deinem `Cargo.toml` hinzu:

```toml
[dependencies]
erebor-engine = { path = "../erebor-engine" }
```

## Lizenz

Siehe LICENSE-Datei.