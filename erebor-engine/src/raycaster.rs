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

//! Raycasting first-person renderer.
//!
//! This module implements a classic raycasting algorithm similar to Wolfenstein 3D,
//! rendering a 2.5D first-person view using ASCII characters. It casts rays from
//! the player's position in their facing direction to determine wall distances
//! and render a pseudo-3D perspective.

use crate::{Direction, Entity, Map, Position};

/// Represents a single ray cast result.
#[derive(Debug, Clone)]
pub struct RayHit {
    /// Distance to the hit point
    pub distance: f32,
    /// Whether a wall was hit
    pub hit_wall: bool,
    /// The tile position that was hit
    pub hit_position: Position,
    /// Whether the hit was on a horizontal or vertical wall face
    pub is_vertical_wall: bool,
}

/// Raycaster for rendering first-person view.
pub struct Raycaster {
    /// Field of view in degrees (typically 60-90)
    pub fov: f32,
    /// Number of rays to cast (affects resolution)
    pub num_rays: usize,
}

impl Raycaster {
    /// Creates a new raycaster with default settings.
    pub fn new() -> Self {
        Self {
            fov: 75.0,
            num_rays: 80,
        }
    }

    /// Casts a single ray from position in direction and returns hit information.
    fn cast_ray(
        &self,
        map: &Map,
        start_pos: Position,
        angle: f32,
    ) -> RayHit {
        let ray_dir_x = angle.cos();
        let ray_dir_y = angle.sin();

        // DDA algorithm variables
        let mut map_x = start_pos.x;
        let mut map_y = start_pos.y;

        let delta_dist_x = if ray_dir_x.abs() > 1e-10 {
            (1.0 / ray_dir_x).abs()
        } else {
            f32::MAX
        };
        let delta_dist_y = if ray_dir_y.abs() > 1e-10 {
            (1.0 / ray_dir_y).abs()
        } else {
            f32::MAX
        };

        let (step_x, mut side_dist_x) = if ray_dir_x < 0.0 {
            let dist = (start_pos.x as f32 - map_x as f32) * delta_dist_x;
            (-1, dist)
        } else {
            let dist = (map_x as f32 + 1.0 - start_pos.x as f32) * delta_dist_x;
            (1, dist)
        };

        let (step_y, mut side_dist_y) = if ray_dir_y < 0.0 {
            let dist = (start_pos.y as f32 - map_y as f32) * delta_dist_y;
            (-1, dist)
        } else {
            let dist = (map_y as f32 + 1.0 - start_pos.y as f32) * delta_dist_y;
            (1, dist)
        };

        let mut hit = false;
        let mut is_vertical = false;
        let max_distance = 20.0;
        let mut distance = 0.0;

        // DDA loop
        while !hit && distance < max_distance {
            if side_dist_x < side_dist_y {
                side_dist_x += delta_dist_x;
                map_x += step_x;
                is_vertical = true;
                distance = side_dist_x;
            } else {
                side_dist_y += delta_dist_y;
                map_y += step_y;
                is_vertical = false;
                distance = side_dist_y;
            }

            // Check if ray has hit a wall
            let pos = Position::new(map_x, map_y);
            if !map.in_bounds(pos) || !map.is_walkable(pos) {
                hit = true;
            }
        }

        RayHit {
            distance,
            hit_wall: hit,
            hit_position: Position::new(map_x, map_y),
            is_vertical_wall: is_vertical,
        }
    }

    /// Casts all rays and returns the hit information for each ray.
    pub fn cast_rays(
        &self,
        map: &Map,
        player_pos: Position,
        direction: Direction,
    ) -> Vec<RayHit> {
        let base_angle = match direction {
            Direction::North => -std::f32::consts::PI / 2.0,
            Direction::East => 0.0,
            Direction::South => std::f32::consts::PI / 2.0,
            Direction::West => std::f32::consts::PI,
        };

        let fov_rad = self.fov.to_radians();
        let angle_step = fov_rad / self.num_rays as f32;

        (0..self.num_rays)
            .map(|i| {
                let ray_angle = base_angle + (i as f32 - self.num_rays as f32 / 2.0) * angle_step;
                self.cast_ray(map, player_pos, ray_angle)
            })
            .collect()
    }

    /// Gets the height of a wall slice based on distance.
    pub fn get_wall_height(&self, distance: f32, screen_height: u16) -> u16 {
        if distance < 0.1 {
            return screen_height;
        }
        let height = (screen_height as f32 / distance).min(screen_height as f32);
        height as u16
    }

    /// Returns the ASCII character to use for a wall at given distance.
    pub fn get_wall_char(&self, distance: f32, is_vertical: bool) -> char {
        // Different characters for different distances (depth perception)
        let depth_char = if distance < 2.0 {
            if is_vertical { '█' } else { '▓' }
        } else if distance < 4.0 {
            if is_vertical { '▓' } else { '▒' }
        } else if distance < 8.0 {
            if is_vertical { '▒' } else { '░' }
        } else if distance < 12.0 {
            '░'
        } else {
            '·'
        };
        depth_char
    }

    /// Finds entities visible in a ray.
    pub fn find_entities_in_ray<'a>(
        &self,
        entities: &'a [Entity],
        player_pos: Position,
        ray_angle: f32,
        max_distance: f32,
    ) -> Option<(&'a Entity, f32)> {
        let _ray_dir_x = ray_angle.cos();
        let _ray_dir_y = ray_angle.sin();

        entities
            .iter()
            .filter(|entity| entity.position != player_pos)
            .filter_map(|entity| {
                // Calculate vector from player to entity
                let dx = entity.position.x as f32 - player_pos.x as f32;
                let dy = entity.position.y as f32 - player_pos.y as f32;
                let distance = (dx * dx + dy * dy).sqrt();

                if distance > max_distance {
                    return None;
                }

                // Calculate angle to entity
                let angle_to_entity = dy.atan2(dx);
                let angle_diff = (angle_to_entity - ray_angle).abs();

                // Check if entity is within a narrow cone around the ray
                if angle_diff < 0.1 {
                    Some((entity, distance))
                } else {
                    None
                }
            })
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
    }
}

impl Default for Raycaster {
    fn default() -> Self {
        Self::new()
    }
}
