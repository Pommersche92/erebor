# Erebor - The Lonely Mountain

A classic turn-based roguelike game with ASCII graphics, developed in Rust using [ratatui](https://github.com/ratatui-org/ratatui).

> *"The Lonely Mountain - A Roguelike Journey through the halls of Erebor"*

## 🚀 Quick Start

```bash
# Clone and run
git clone https://github.com/USERNAME/erebor.git
cd erebor
cargo run --release
```

## 📦 Workspace Structure

This project is organized as a **Cargo Workspace** with two crates:

```
erebor/                          # Workspace Root (Monorepo)
├── Cargo.toml                   # Workspace configuration
├── erebor-engine/               # Roguelike Engine (Library)
│   ├── src/                     # Engine code
│   └── README.md                # Engine documentation
└── erebor/                      # Erebor Game (Binary)
    ├── src/                     # Game code with LOTR theming
    └── README.md                # Game documentation
```

### erebor-engine (Library)

Complete roguelike engine as a reusable library:

- ⚙️ Entity management (Player, Monsters, Items)
- 🗺️ Map generation (procedurally generated dungeons)
- ⚔️ Combat system with stats
- 🔄 Turn management
- 👁️ Field of View (FOV) calculation
- ⌨️ Input system (keyboard mapping)
- 🎨 UI rendering (ratatui integration)
- 🎮 Game logic and state management
- 🎯 Menu system (main and pause menus)

**→ [erebor-engine/README.md](erebor-engine/README.md)** for details

### erebor (Binary)

LOTR-themed roguelike game:

- 🎬 Main entry point with event loop
- 🖥️ Terminal setup and management
- 🎨 Lord of the Rings theming (logo, menu texts)
- 🏗️ Modular structure (terminal, theme, event_handler, game_loop)

**→ [erebor/README.md](erebor/README.md)** for details

## ✨ Features

- 🎨 **Main Menu and Pause Screen**: Stylized ASCII art logo with Lord of the Rings theme
- 🎮 **Menu Navigation**: Intuitive navigation with WASD or arrow keys
- 🎭 **Thematic Customization**: Menu texts and logo are customizable in the game binary
- 🗺️ **Procedurally Generated Dungeons**: Rooms and corridors
- 👹 **Various Monster Types**: Goblins, Orcs, Trolls
- ⚔️ **Turn-based Combat System**: Tactical battles
- 👁️ **Field of View**: Dynamic lighting and visibility
- 📊 **Clear Multi-Panel UI**:
  - **Game Screen** (Center): Main view with ASCII graphics
  - **Quest Log** (Left): Current quests
  - **Inventory** (Right): Items and player stats
  - **Minimap** (Top Right): Overview map of the dungeon
  - **Combat Log** (Bottom): Events and combat messages

## 🛠️ Installation & Execution

### Prerequisites

- Rust (current stable version) - [rustup.rs](https://rustup.rs/)
- Cargo (installed with Rust)

### Build & Run

```bash
# In workspace root
cargo build --release
cargo run --release
```

Or run the game binary specifically:

```bash
cargo run --release --bin erebor
```

## 🎮 Controls

### Main Menu / Pause Menu

- `W` / `↑` - Move menu up
- `S` / `↓` - Move menu down
- `Enter` - Select option
- `ESC` - Back / Resume (in pause menu)

### Movement (WASD)

- `W` - Move up
- `A` - Move left
- `S` - Move down
- `D` - Move right
- `Q` - Diagonal up-left
- `E` - Diagonal up-right
- `Z` - Diagonal down-left
- `C` - Diagonal down-right

### Combat & Other

- **Attack**: Move into a monster to attack it
- `.` or `Space` - Wait (skip turn)
- `ESC` - Open pause menu

## 🎲 Game Mechanics

- **Turn-based**: Each action costs one turn
- **Field of View**: You only see areas within your field of view (8 tile radius)
- **Explored Terrain**: Already visited areas remain visible on the map (grayed out)
- **Monster AI**: Monsters move towards you when they can see you
- **Combat**: Damage calculation based on attack and defense values

## 📝 Symbols

- `@` - Player (Green)
- `g` - Goblin (Red)
- `o` - Orc (Red)
- `T` - Troll (Red)
- `#` - Wall
- `.` - Floor
- `+` - Door

## 🔧 Development

### Running Tests

```bash
# All tests in workspace
cargo test

# Only engine tests
cargo test -p erebor-engine
```

### Code Structure

**erebor-engine/src:**
- `entity.rs` - Entity definitions (Player, Monster, Items)
- `map.rs` - Map generation and management
- `combat.rs` - Combat system
- `turn.rs` - Turn management
- `fov.rs` - Field of View calculation (Shadowcasting)
- `position.rs` - Position utilities
- `input.rs` - Input handling and action system
- `menu.rs` - Menu system (States, Items, Navigation)
- `game.rs` - Game logic and state management
- `ui.rs` - UI rendering with ratatui (all panels)

**erebor/src:**
- `main.rs` - Entry point
- `terminal.rs` - Terminal setup and cleanup
- `theme.rs` - LOTR theming (logo, menu texts)
- `event_handler.rs` - Event processing for all states
- `game_loop.rs` - Main game loop

### Creating Your Own Roguelike

The `erebor-engine` is designed to be reusable:

```toml
# In your Cargo.toml
[dependencies]
erebor-engine = { path = "../erebor-engine" }
```

Create your own theming, logo and menu texts like in `erebor/src/theme.rs`.

## 🚀 Roadmap

See [TODO.md](TODO.md) for planned features and improvements.

## 📄 License

This project is licensed under the GNU General Public License v2.0 - see the [LICENSE](LICENSE) file for details.

## 🙏 Credits

- **ratatui** - Terminal UI Framework
- **crossterm** - Cross-platform Terminal Manipulation
- **rand** - Random Number Generation

---

*Developed with ❤️ and Rust 🦀*
