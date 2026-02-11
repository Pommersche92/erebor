use crate::{Game, GameContext, GameState, Menu, TurnState};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame,
};

pub fn render_game_context(f: &mut Frame, ctx: &GameContext) {
    match ctx.state {
        GameState::MainMenu => render_menu(f, &ctx.main_menu, &ctx.logo, "Main Menu"),
        GameState::Paused => {
            // Render game im Hintergrund
            if let Some(game) = &ctx.game {
                render_ui(f, game);
            }
            // Render pause menu darüber
            render_menu_overlay(f, &ctx.pause_menu, &ctx.logo, "Paused");
        }
        GameState::Playing => {
            if let Some(game) = &ctx.game {
                render_ui(f, game);
            }
        }
    }
}

pub fn render_menu(f: &mut Frame, menu: &Menu, logo: &[String], _title: &str) {
    let size = f.area();

    // Zentriertes Layout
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

    // Logo rendern
    let logo_lines: Vec<Line> = logo
        .iter()
        .map(|line| Line::from(Span::styled(line.clone(), Style::default().fg(Color::Cyan))))
        .collect();

    let logo_paragraph = Paragraph::new(logo_lines).alignment(Alignment::Center);
    f.render_widget(logo_paragraph, horizontal_chunks[1]);

    // Menü-Items rendern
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

pub fn render_menu_overlay(f: &mut Frame, menu: &Menu, logo: &[String], _title: &str) {
    let size = f.area();

    // Vollständiger schwarzer Hintergrund - Fülle jeden Bereich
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

    // Overlay-Bereich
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

    // Logo-Block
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

    // Menü-Block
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

pub fn render_ui(f: &mut Frame, game: &Game) {
    let size = f.area();

    // Hauptlayout: Links (Questlog), Mitte (Spiel + Log), Rechts (Minimap + Inventar)
    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(25), // Questlog links
            Constraint::Min(40),    // Spiel + Log (Mitte)
            Constraint::Length(25), // Minimap + Inventar rechts
        ])
        .split(size);

    // Mittlerer Bereich: Oben (Spielfeld), Unten (Kampflog)
    let middle_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(30),    // Spielbereich
            Constraint::Length(12), // Kampflog
        ])
        .split(main_chunks[1]);

    // Rechter Bereich: Oben (Minimap), Unten (Inventar)
    // Minimap muss quadratisch sein: 25 Zeichen breit = 25 Zeilen hoch (inkl. Border)
    let right_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(27), // Minimap (quadratisch: 25 Breite + 2 Border = 27 Höhe für Ausgleich)
            Constraint::Min(10),    // Inventar
        ])
        .split(main_chunks[2]);

    // Render alle Panels
    render_questlog(f, main_chunks[0], game);
    render_game_view(f, middle_chunks[0], game);
    render_combat_log(f, middle_chunks[1], game);
    render_minimap(f, right_chunks[0], game);
    render_inventory(f, right_chunks[1], game);
}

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

fn render_game_view(f: &mut Frame, area: Rect, game: &Game) {
    let title = if game.turn_manager.state == TurnState::GameOver {
        "Erebor - GAME OVER (ESC = Menü)"
    } else {
        "Erebor (WASD = Bewegung, ESC = Pause)"
    };

    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));

    let inner = block.inner(area);
    f.render_widget(block, area);

    // Berechne sichtbaren Bereich
    let view_width = inner.width as i32;
    let view_height = inner.height as i32;

    let camera_x = game.player.position.x - view_width / 2;
    let camera_y = game.player.position.y - view_height / 2;

    // Render Map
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

fn render_minimap(f: &mut Frame, area: Rect, game: &Game) {
    let block = Block::default()
        .title("Minimap")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Magenta));

    let inner = block.inner(area);
    f.render_widget(block, area);

    // Skalierung: Map (80x45) -> Minimap (inner.width x inner.height)
    let scale_x = game.map.width as f32 / inner.width as f32;
    let scale_y = game.map.height as f32 / inner.height as f32;

    // Sammle Monster-Positionen für schnellere Lookup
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
            // Sample die Map-Position für dieses Minimap-Pixel (center-sampling)
            let map_x = ((x as f32 + 0.5) * scale_x) as i32;
            let map_y = ((y as f32 + 0.5) * scale_y) as i32;
            let pos = crate::Position::new(map_x, map_y);

            // Prüfe was an dieser EXAKTEN Position ist  (Priorität: Spieler > Monster > Terrain)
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

fn render_combat_log(f: &mut Frame, area: Rect, game: &Game) {
    let block = Block::default()
        .title("Kampflog")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Red));

    // Zeige nur die letzten Nachrichten
    let max_messages = area.height.saturating_sub(2) as usize;
    let start_idx = game.message_log.len().saturating_sub(max_messages);
    let messages: Vec<ListItem> = game.message_log[start_idx..]
        .iter()
        .map(|msg| ListItem::new(msg.as_str()))
        .collect();

    let list = List::new(messages).block(block);
    f.render_widget(list, area);
}

fn render_inventory(f: &mut Frame, area: Rect, game: &Game) {
    let block = Block::default()
        .title("Inventar")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Green));

    // Spieler-Stats oben
    let stats_height = 6;
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(stats_height), Constraint::Min(10)])
        .split(block.inner(area));

    f.render_widget(block, area);

    // Stats anzeigen
    if let Some(stats) = &game.player.stats {
        let stats_text = vec![
            Line::from(Span::styled(
                game.player.name.clone(),
                Style::default().add_modifier(Modifier::BOLD),
            )),
            Line::from(format!("HP: {}/{}", stats.hp, stats.max_hp)),
            Line::from(format!("Angriff: {}", stats.attack)),
            Line::from(format!("Verteidigung: {}", stats.defense)),
            Line::from(format!("Runde: {}", game.turn_manager.turn_count)),
        ];
        let stats_paragraph = Paragraph::new(stats_text);
        f.render_widget(stats_paragraph, chunks[0]);
    }

    // Inventar Items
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
