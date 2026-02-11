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

//! User interface rendering with ratatui.
//!
//! This module handles all UI rendering using the ratatui terminal UI library.
//! It provides functions to render the game view, menus, HUD elements including
//! quest log, minimap, inventory, and combat log.

use crate::{Game, GameContext, GameState, Menu, TurnState, ViewMode};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame,
};

/// Renders the game context based on current state.
///
/// This is the main entry point for UI rendering, which dispatches to
/// the appropriate rendering function based on game state.
///
/// # Arguments
///
/// * `f` - The ratatui frame to render to
/// * `ctx` - The game context containing state and game data
pub fn render_game_context(f: &mut Frame, ctx: &GameContext) {
    match ctx.state {
        GameState::MainMenu => render_menu(f, &ctx.main_menu, &ctx.logo, "Main Menu"),
        GameState::Paused => {
            // Render game in background
            if let Some(game) = &ctx.game {
                render_ui(f, game);
            }
            // Render pause menu overlay
            render_menu_overlay(f, &ctx.pause_menu, &ctx.logo, "Paused");
        }
        GameState::Playing => {
            if let Some(game) = &ctx.game {
                render_ui(f, game);
            }
        }
    }
}

/// Renders a menu screen with logo and menu items.
///
/// # Arguments
///
/// * `f` - The ratatui frame to render to
/// * `menu` - The menu to display
/// * `logo` - ASCII art logo lines
/// * `_title` - Title for the menu (currently unused)
pub fn render_menu(f: &mut Frame, menu: &Menu, logo: &[String], _title: &str) {
    let size = f.area();

    // Centered layout
    let vertical_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(20),
            Constraint::Length(logo.len() as u16 + 2),
            Constraint::Length(menu.items.len() as u16 + 2),
            Constraint::Percentage(20),
        ])
        .split(size);

    let horizontal_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Percentage(50),
            Constraint::Percentage(25),
        ])
        .split(vertical_chunks[1]);

    // Render logo
    let logo_lines: Vec<Line> = logo
        .iter()
        .map(|line| Line::from(Span::styled(line.clone(), Style::default().fg(Color::Cyan))))
        .collect();

    let logo_paragraph = Paragraph::new(logo_lines).alignment(Alignment::Center);
    f.render_widget(logo_paragraph, horizontal_chunks[1]);

    // Render menu items
    let menu_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(25),
            Constraint::Percentage(50),
            Constraint::Percentage(25),
        ])
        .split(vertical_chunks[2]);

    let items: Vec<ListItem> = menu
        .items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let style = if i == menu.selected_index {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };
            let prefix = if i == menu.selected_index { "> " } else { "  " };
            ListItem::new(format!("{}{}", prefix, item.label)).style(style)
        })
        .collect();

    let list = List::new(items);
    f.render_widget(list, menu_chunks[1]);
}

/// Renders a menu overlay with a black background.
///
/// Used for the pause menu to display over the game view.
///
/// # Arguments
///
/// * `f` - The ratatui frame to render to
/// * `menu` - The menu to display
/// * `logo` - ASCII art logo lines
/// * `_title` - Title for the menu (currently unused)
pub fn render_menu_overlay(f: &mut Frame, menu: &Menu, logo: &[String], _title: &str) {
    let size = f.area();

    // Complete black background - fill every area
    let background_lines: Vec<Line> = (0..size.height)
        .map(|_| {
            Line::from(
                " ".repeat(size.width as usize)
            )
        })
        .collect();
    
    let background = Paragraph::new(background_lines)
        .style(Style::default().bg(Color::Black).fg(Color::Black));
    f.render_widget(background, size);

    // Overlay area
    let vertical_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(15),
            Constraint::Length(logo.len() as u16 + 4),
            Constraint::Length(menu.items.len() as u16 + 4),
            Constraint::Percentage(15),
        ])
        .split(size);

    let horizontal_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(20),
            Constraint::Percentage(60),
            Constraint::Percentage(20),
        ])
        .split(vertical_chunks[1]);

    // Logo block
    let logo_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan))
        .style(Style::default().bg(Color::Black));

    let logo_inner = logo_block.inner(horizontal_chunks[1]);
    f.render_widget(logo_block, horizontal_chunks[1]);

    let logo_lines: Vec<Line> = logo
        .iter()
        .map(|line| Line::from(Span::styled(line.clone(), Style::default().fg(Color::Cyan).bg(Color::Black))))
        .collect();

    let logo_paragraph = Paragraph::new(logo_lines)
        .alignment(Alignment::Center)
        .style(Style::default().bg(Color::Black));
    f.render_widget(logo_paragraph, logo_inner);

    // Menu block
    let menu_horizontal_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(20),
            Constraint::Percentage(60),
            Constraint::Percentage(20),
        ])
        .split(vertical_chunks[2]);

    let menu_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow))
        .style(Style::default().bg(Color::Black));

    let menu_inner = menu_block.inner(menu_horizontal_chunks[1]);
    f.render_widget(menu_block, menu_horizontal_chunks[1]);

    let items: Vec<ListItem> = menu
        .items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let style = if i == menu.selected_index {
                Style::default()
                    .fg(Color::Yellow)
                    .bg(Color::Black)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White).bg(Color::Black)
            };
            let prefix = if i == menu.selected_index { "> " } else { "  " };
            ListItem::new(format!("{}{}", prefix, item.label)).style(style)
        })
        .collect();

    let list = List::new(items)
        .style(Style::default().bg(Color::Black));
    f.render_widget(list, menu_inner);
}

/// Renders the main game UI with all panels.
///
/// Layout consists of:
/// - Left top: Minimap (smaller)
/// - Left bottom: Quest log
/// - Center top: Game view
/// - Center bottom: Combat log
/// - Right top: Equipment
/// - Right bottom: Inventory
///
/// # Arguments
///
/// * `f` - The ratatui frame to render to
/// * `game` - The game state to render
pub fn render_ui(f: &mut Frame, game: &Game) {
    let size = f.area();

    // Main layout: Left (Minimap + Quest log), Center (Game + Log), Right (Equipment + Inventory)
    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(25), // Minimap + Quest log left
            Constraint::Min(40),    // Game + Log (center)
            Constraint::Length(25), // Equipment + Inventory right
        ])
        .split(size);

    // Left area: Top (Minimap - smaller), Bottom (Quest log)
    let left_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(14), // Minimap (half height)
            Constraint::Min(10),    // Quest log
        ])
        .split(main_chunks[0]);

    // Center area: Top (Game view), Bottom (Combat log)
    let middle_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(30),    // Game area
            Constraint::Length(12), // Combat log
        ])
        .split(main_chunks[1]);

    // Right area: Top (Equipment), Bottom (Inventory)
    let right_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(14), // Equipment (same height as minimap)
            Constraint::Min(10),    // Inventory
        ])
        .split(main_chunks[2]);

    // Render all panels
    render_minimap(f, left_chunks[0], game);
    render_questlog(f, left_chunks[1], game);
    render_game_view(f, middle_chunks[0], game);
    render_combat_log(f, middle_chunks[1], game);
    render_equipment(f, right_chunks[0], game);
    render_inventory(f, right_chunks[1], game);
}

/// Renders the quest log panel.
///
/// # Arguments
///
/// * `f` - The ratatui frame to render to
/// * `area` - The rectangular area to render in
/// * `game` - The game state containing quests
fn render_questlog(f: &mut Frame, area: Rect, game: &Game) {
    let block = Block::default()
        .title("Quests")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow));

    let items: Vec<ListItem> = game
        .quests
        .iter()
        .map(|q| ListItem::new(format!("• {}", q)))
        .collect();

    let list = List::new(items).block(block);
    f.render_widget(list, area);
}

/// Renders the main game view showing the map, player, and entities.
///
/// The view is centered on the player with a camera system.
/// Shows visible tiles in color, revealed tiles in dark gray, and unexplored in black.
/// Switches between top-down and first-person view based on game.view_mode.
///
/// # Arguments
///
/// * `f` - The ratatui frame to render to
/// * `area` - The rectangular area to render in
/// * `game` - The game state to render
fn render_game_view(f: &mut Frame, area: Rect, game: &Game) {
    match game.view_mode {
        ViewMode::TopDown => render_game_view_topdown(f, area, game),
        ViewMode::FirstPerson => render_game_view_firstperson(f, area, game),
    }
}

/// Renders the top-down 2D view of the game.
fn render_game_view_topdown(f: &mut Frame, area: Rect, game: &Game) {
    let title = if game.turn_manager.state == TurnState::GameOver {
        "Erebor - GAME OVER (ESC = Menu)"
    } else {
        "Erebor (WASD = Move, TAB = Toggle View, ESC = Pause)"
    };

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));

    let inner = block.inner(area);
    f.render_widget(block, area);

    // Calculate visible area
    let view_width = inner.width as i32;
    let view_height = inner.height as i32;

    let camera_x = game.player.position.x - view_width / 2;
    let camera_y = game.player.position.y - view_height / 2;

    // Render map
    let mut lines = Vec::new();
    for y in 0..view_height {
        let mut spans = Vec::new();
        for x in 0..view_width {
            let world_x = camera_x + x;
            let world_y = camera_y + y;
            let pos = crate::Position::new(world_x, world_y);

            let (glyph, color) = if pos == game.player.position {
                ('@', Color::Green)
            } else if let Some(monster) = game
                .get_visible_monsters()
                .iter()
                .find(|m| m.position == pos)
            {
                (monster.glyph, Color::Red)
            } else if game.visible_tiles.contains(&pos) {
                if let Some(tile) = game.map.get_tile(pos) {
                    (tile.glyph(), Color::White)
                } else {
                    (' ', Color::Black)
                }
            } else if game.map.is_revealed(pos) {
                if let Some(tile) = game.map.get_tile(pos) {
                    (tile.glyph(), Color::DarkGray)
                } else {
                    (' ', Color::Black)
                }
            } else {
                (' ', Color::Black)
            };

            spans.push(Span::styled(
                glyph.to_string(),
                Style::default().fg(color),
            ));
        }
        lines.push(Line::from(spans));
    }

    let paragraph = Paragraph::new(lines);
    f.render_widget(paragraph, inner);
}

/// Renders the first-person 3D raycasting view of the game.
fn render_game_view_firstperson(f: &mut Frame, area: Rect, game: &Game) {
    use crate::raycaster::Raycaster;
    
    let direction_str = match game.camera_direction {
        crate::Direction::North => "N",
        crate::Direction::East => "E",
        crate::Direction::South => "S",
        crate::Direction::West => "W",
    };
    
    let title = if game.turn_manager.state == TurnState::GameOver {
        format!("Erebor [FP:{}] - GAME OVER (ESC = Menu)", direction_str)
    } else {
        format!("Erebor [FP:{}] (WASD = Move, QE = Turn, TAB = Toggle View)", direction_str)
    };

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Magenta));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let screen_width = inner.width as usize;
    let screen_height = inner.height as usize;

    // Create raycaster
    let mut raycaster = Raycaster::new();
    raycaster.num_rays = screen_width;

    // Cast rays with entity detection
    let visible_monsters = game.get_visible_monsters();
    let rays = raycaster.cast_rays_with_entities(
        &game.map,
        game.player.position,
        game.camera_direction,
        &visible_monsters,
    );

    // Render the 3D view
    let mut lines = Vec::new();
    for y in 0..screen_height {
        let mut spans = Vec::new();
        for x in 0..screen_width {
            let ray = &rays[x];
            
            // Check if we hit an entity first
            if let Some(entity_idx) = ray.hit_entity {
                let entity = visible_monsters[entity_idx];
                let entity_height = raycaster.get_wall_height(ray.distance, screen_height as u16) as usize;
                let entity_start = (screen_height / 2).saturating_sub(entity_height / 2);
                let entity_end = entity_start + entity_height;
                
                if y >= entity_start && y < entity_end {
                    // Render entity
                    let line_in_sprite = if entity_height > 0 {
                        ((y - entity_start) * entity.ascii_art_3d.len()) / entity_height
                    } else {
                        0
                    };
                    let entity_char = raycaster.get_entity_char(entity, ray, line_in_sprite);
                    
                    // Monster in gift green
                    spans.push(Span::styled(
                        entity_char.to_string(),
                        Style::default().fg(Color::Rgb(0, 255, 50)),
                    ));
                    continue;
                }
            }
            
            if !ray.hit_wall {
                // Sky or far distance - use ceiling/floor color
                let c = ' ';
                let color = Color::Rgb(40, 40, 40); // Dark gray
                spans.push(Span::styled(
                    c.to_string(),
                    Style::default().fg(color).bg(color),
                ));
                continue;
            }

            let wall_height = raycaster.get_wall_height(ray.distance, screen_height as u16) as usize;
            let wall_start = (screen_height / 2).saturating_sub(wall_height / 2);
            let wall_end = wall_start + wall_height;

            let (glyph, color) = if y < wall_start {
                // Ceiling - solid dark gray
                (' ', Color::Rgb(40, 40, 40))
            } else if y < wall_end {
                // Wall - dark red with distance-based shading
                let wall_char = raycaster.get_wall_char(ray.distance, ray.is_vertical_wall);
                let wall_color = if ray.distance < 1.5 {
                    Color::Rgb(180, 0, 0) // Bright red
                } else if ray.distance < 3.0 {
                    Color::Rgb(140, 0, 0) // Medium red
                } else if ray.distance < 5.0 {
                    Color::Rgb(100, 0, 0) // Dark red
                } else if ray.distance < 8.0 {
                    Color::Rgb(70, 0, 0) // Very dark red
                } else {
                    Color::Rgb(40, 0, 0) // Almost black red
                };
                (wall_char, wall_color)
            } else {
                // Floor - solid dark gray
                (' ', Color::Rgb(40, 40, 40))
            };

            spans.push(Span::styled(
                glyph.to_string(),
                Style::default().fg(color).bg(if y < wall_start || y >= wall_end {
                    color // Use color as background for ceiling/floor
                } else {
                    Color::Black // Normal background for walls
                }),
            ));
        }
        lines.push(Line::from(spans));
    }

    let paragraph = Paragraph::new(lines);
    f.render_widget(paragraph, inner);
}

/// Renders the minimap showing the overall dungeon layout.
///
/// The minimap scales the full map down to fit in a small area.
/// Shows player position, monsters, and terrain.
///
/// # Arguments
///
/// * `f` - The ratatui frame to render to
/// * `area` - The rectangular area to render in
/// * `game` - The game state to render
fn render_minimap(f: &mut Frame, area: Rect, game: &Game) {
    let block = Block::default()
        .title("Minimap")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Magenta));

    let inner = block.inner(area);
    f.render_widget(block, area);

    // Scaling: Map (80x45) -> Minimap (inner.width x inner.height)
    let scale_x = game.map.width as f32 / inner.width as f32;
    let scale_y = game.map.height as f32 / inner.height as f32;

    // Collect monster positions for faster lookup
    let monster_positions: std::collections::HashSet<crate::Position> = game
        .monsters
        .iter()
        .filter(|m| m.is_alive())
        .map(|m| m.position)
        .collect();

    let mut lines = Vec::new();
    for y in 0..inner.height {
        let mut spans = Vec::new();
        for x in 0..inner.width {
            // Sample the map position for this minimap pixel (center-sampling)
            let map_x = ((x as f32 + 0.5) * scale_x) as i32;
            let map_y = ((y as f32 + 0.5) * scale_y) as i32;
            let pos = crate::Position::new(map_x, map_y);

            // Check what's at this EXACT position (Priority: Player > Monster > Terrain)
            let (glyph, color) = if pos == game.player.position {
                ('@', Color::Green)
            } else if monster_positions.contains(&pos) {
                ('M', Color::Red)
            } else if game.map.is_revealed(pos) {
                if game.map.is_walkable(pos) {
                    ('·', Color::DarkGray)
                } else {
                    ('█', Color::Gray)
                }
            } else {
                (' ', Color::Black)
            };

            spans.push(Span::styled(glyph.to_string(), Style::default().fg(color)));
        }
        lines.push(Line::from(spans));
    }

    let paragraph = Paragraph::new(lines);
    f.render_widget(paragraph, inner);
}

/// Renders the combat log showing recent messages.
///
/// # Arguments
///
/// * `f` - The ratatui frame to render to
/// * `area` - The rectangular area to render in
/// * `game` - The game state containing messages
fn render_combat_log(f: &mut Frame, area: Rect, game: &Game) {
    let block = Block::default()
        .title("Combat Log")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Red));

    // Show only the most recent messages
    let max_messages = area.height.saturating_sub(2) as usize;
    let start_idx = game.message_log.len().saturating_sub(max_messages);
    let messages: Vec<ListItem> = game.message_log[start_idx..]
        .iter()
        .map(|msg| ListItem::new(msg.as_str()))
        .collect();

    let list = List::new(messages).block(block);
    f.render_widget(list, area);
}

/// Renders the inventory panel with player stats and items.
///
/// # Arguments
///
/// * `f` - The ratatui frame to render to
/// * `area` - The rectangular area to render in
/// * `game` - The game state containing inventory and stats
fn render_inventory(f: &mut Frame, area: Rect, game: &Game) {
    let block = Block::default()
        .title("Inventory")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Green));

    // Player stats at top
    let stats_height = 6;
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(stats_height), Constraint::Min(10)])
        .split(block.inner(area));

    f.render_widget(block, area);

    // Display stats
    if let Some(stats) = &game.player.stats {
        let stats_text = vec![
            Line::from(Span::styled(
                game.player.name.clone(),
                Style::default().add_modifier(Modifier::BOLD),
            )),
            Line::from(format!("HP: {}/{}", stats.hp, stats.max_hp)),
            Line::from(format!("Attack: {}", stats.attack)),
            Line::from(format!("Defense: {}", stats.defense)),
            Line::from(format!("Turn: {}", game.turn_manager.turn_count)),
        ];
        let stats_paragraph = Paragraph::new(stats_text);
        f.render_widget(stats_paragraph, chunks[0]);
    }

    // Inventory items
    let items: Vec<ListItem> = game
        .inventory
        .iter()
        .enumerate()
        .map(|(i, item)| ListItem::new(format!("{}. {}", i + 1, item)))
        .collect();

    let inv_block = Block::default().title("Items").borders(Borders::TOP);
    let list = List::new(items).block(inv_block);
    f.render_widget(list, chunks[1]);
}

/// Renders the equipment panel showing equipped items.
///
/// # Arguments
///
/// * `f` - The ratatui frame to render to
/// * `area` - The rectangular area to render in
/// * `game` - The game state containing equipment
fn render_equipment(f: &mut Frame, area: Rect, game: &Game) {
    let block = Block::default()
        .title("Equipment")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));

    let inner = block.inner(area);
    f.render_widget(block, area);

    // Display equipped items
    let items: Vec<ListItem> = game
        .equipment
        .iter()
        .map(|item| ListItem::new(format!("• {}", item)))
        .collect();

    let list = List::new(items);
    f.render_widget(list, inner);
}
