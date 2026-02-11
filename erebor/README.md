# Erebor - The Lonely Mountain

A Lord of the Rings themed roguelike game built with the erebor-engine.

## Description

Embark on a journey through the halls of Erebor, the Lonely Mountain. This classic turn-based roguelike features:

- **LOTR Theming**: Immerse yourself in Tolkien's world with themed menus and ASCII art
- **Turn-based Combat**: Face goblins, orcs, and trolls in tactical battles
- **Procedural Dungeons**: Each playthrough offers a unique dungeon layout
- **Multi-Panel UI**: Clear view of your adventure with quest log, minimap, inventory, and combat log

## Controls

### Movement
- `W` - Move up
- `A` - Move left
- `S` - Move down
- `D` - Move right
- `Q`, `E`, `Z`, `C` - Diagonal movement

### Other
- `.` or `Space` - Wait (skip turn)
- `ESC` - Pause menu

## Game Mechanics

- **Field of View**: You can only see what's within your line of sight
- **Turn-based**: Every action costs a turn - plan strategically!
- **Combat**: Engage monsters by moving into them
- **Exploration**: Discover rooms, corridors, and face increasing danger

## Code Structure

The game is organized into modular components:

- `main.rs` - Entry point and initialization
- `terminal.rs` - Terminal setup and restoration
- `theme.rs` - LOTR theming (logo, menu texts)
- `event_handler.rs` - Event processing for all game states
- `game_loop.rs` - Main game loop

## Customization

Want to create your own themed roguelike? The erebor-engine makes it easy:

1. Create a new binary project
2. Add erebor-engine as a dependency
3. Customize the theming in `theme.rs`:
   - Create your own ASCII art logo
   - Write thematic menu items
   - Add your own flavor text

See `theme.rs` for examples of how to theme the game.

## License

Licensed under the GNU General Public License v2.0 - see the [LICENSE](LICENSE) file for details.
