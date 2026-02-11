use crate::{Map, Position};
use std::collections::HashSet;

/// Berechnet Field of View mit einem einfachen Shadowcasting-Algorithmus
pub fn calculate_fov(map: &Map, origin: Position, range: i32) -> HashSet<Position> {
    let mut visible = HashSet::new();
    visible.insert(origin);

    for i in 0..360 {
        let angle = (i as f32) * std::f32::consts::PI / 180.0;
        let mut blocked = false;

        for distance in 1..=range {
            if blocked {
                break;
            }

            let x = origin.x + (angle.cos() * distance as f32).round() as i32;
            let y = origin.y + (angle.sin() * distance as f32).round() as i32;
            let pos = Position::new(x, y);

            if !map.in_bounds(pos) {
                break;
            }

            visible.insert(pos);

            if !map.is_transparent(pos) {
                blocked = true;
            }
        }
    }

    visible
}
