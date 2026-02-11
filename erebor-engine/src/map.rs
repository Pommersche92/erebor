use crate::Position;
use rand::Rng;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tile {
    Floor,
    Wall,
    Door,
    StairsDown,
    StairsUp,
}

impl Tile {
    pub fn is_walkable(&self) -> bool {
        matches!(self, Tile::Floor | Tile::Door | Tile::StairsDown | Tile::StairsUp)
    }

    pub fn is_transparent(&self) -> bool {
        matches!(self, Tile::Floor | Tile::Door | Tile::StairsDown | Tile::StairsUp)
    }

    pub fn glyph(&self) -> char {
        match self {
            Tile::Floor => '.',
            Tile::Wall => '#',
            Tile::Door => '+',
            Tile::StairsDown => '>',
            Tile::StairsUp => '<',
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Map {
    pub width: i32,
    pub height: i32,
    pub tiles: Vec<Tile>,
    pub revealed: Vec<bool>,
}

impl Map {
    pub fn new(width: i32, height: i32) -> Self {
        let size = (width * height) as usize;
        Self {
            width,
            height,
            tiles: vec![Tile::Floor; size],
            revealed: vec![false; size],
        }
    }

    pub fn idx(&self, x: i32, y: i32) -> usize {
        (y * self.width + x) as usize
    }

    pub fn in_bounds(&self, pos: Position) -> bool {
        pos.x >= 0 && pos.x < self.width && pos.y >= 0 && pos.y < self.height
    }

    pub fn get_tile(&self, pos: Position) -> Option<Tile> {
        if self.in_bounds(pos) {
            Some(self.tiles[self.idx(pos.x, pos.y)])
        } else {
            None
        }
    }

    pub fn set_tile(&mut self, pos: Position, tile: Tile) {
        if self.in_bounds(pos) {
            let idx = self.idx(pos.x, pos.y);
            self.tiles[idx] = tile;
        }
    }

    pub fn is_walkable(&self, pos: Position) -> bool {
        self.get_tile(pos).map_or(false, |t| t.is_walkable())
    }

    pub fn is_transparent(&self, pos: Position) -> bool {
        self.get_tile(pos).map_or(false, |t| t.is_transparent())
    }

    pub fn reveal(&mut self, pos: Position) {
        if self.in_bounds(pos) {
            let idx = self.idx(pos.x, pos.y);
            self.revealed[idx] = true;
        }
    }

    pub fn is_revealed(&self, pos: Position) -> bool {
        if self.in_bounds(pos) {
            self.revealed[self.idx(pos.x, pos.y)]
        } else {
            false
        }
    }

    /// Generiert eine einfache Dungeon-Map mit Räumen und Korridoren
    pub fn generate_dungeon(width: i32, height: i32, max_rooms: usize) -> Self {
        let mut map = Self::new(width, height);
        
        // Initialisiere mit Wänden
        for tile in map.tiles.iter_mut() {
            *tile = Tile::Wall;
        }

        let mut rng = rand::thread_rng();
        let mut rooms = Vec::new();

        for _ in 0..max_rooms {
            let w = rng.gen_range(4..10);
            let h = rng.gen_range(4..8);
            let x = rng.gen_range(1..width - w - 1);
            let y = rng.gen_range(1..height - h - 1);

            let new_room = Rect::new(x, y, w, h);
            
            // Prüfe Überschneidungen
            let mut ok = true;
            for room in rooms.iter() {
                if new_room.intersects(room) {
                    ok = false;
                    break;
                }
            }

            if ok {
                map.create_room(&new_room);

                if !rooms.is_empty() {
                    let prev_room = &rooms[rooms.len() - 1];
                    let (prev_x, prev_y) = prev_room.center();
                    let (new_x, new_y) = new_room.center();

                    if rng.gen_bool(0.5) {
                        map.create_horizontal_tunnel(prev_x, new_x, prev_y);
                        map.create_vertical_tunnel(prev_y, new_y, new_x);
                    } else {
                        map.create_vertical_tunnel(prev_y, new_y, prev_x);
                        map.create_horizontal_tunnel(prev_x, new_x, new_y);
                    }
                }

                rooms.push(new_room);
            }
        }

        map
    }

    fn create_room(&mut self, room: &Rect) {
        for y in (room.y1 + 1)..room.y2 {
            for x in (room.x1 + 1)..room.x2 {
                let idx = self.idx(x, y);
                self.tiles[idx] = Tile::Floor;
            }
        }
    }

    fn create_horizontal_tunnel(&mut self, x1: i32, x2: i32, y: i32) {
        for x in x1.min(x2)..=x1.max(x2) {
            let idx = self.idx(x, y);
            if idx < self.tiles.len() {
                self.tiles[idx] = Tile::Floor;
            }
        }
    }

    fn create_vertical_tunnel(&mut self, y1: i32, y2: i32, x: i32) {
        for y in y1.min(y2)..=y1.max(y2) {
            let idx = self.idx(x, y);
            if idx < self.tiles.len() {
                self.tiles[idx] = Tile::Floor;
            }
        }
    }

    pub fn get_random_walkable_position(&self) -> Option<Position> {
        let mut rng = rand::thread_rng();
        for _ in 0..100 {
            let x = rng.gen_range(0..self.width);
            let y = rng.gen_range(0..self.height);
            let pos = Position::new(x, y);
            if self.is_walkable(pos) {
                return Some(pos);
            }
        }
        None
    }
}

#[derive(Debug, Clone, Copy)]
struct Rect {
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
}

impl Rect {
    fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self {
            x1: x,
            y1: y,
            x2: x + w,
            y2: y + h,
        }
    }

    fn center(&self) -> (i32, i32) {
        ((self.x1 + self.x2) / 2, (self.y1 + self.y2) / 2)
    }

    fn intersects(&self, other: &Rect) -> bool {
        self.x1 <= other.x2 && self.x2 >= other.x1 && self.y1 <= other.y2 && self.y2 >= other.y1
    }
}
