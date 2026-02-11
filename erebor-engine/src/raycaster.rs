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
    /// Optional entity hit (closer than wall)
    pub hit_entity: Option<usize>,
    /// The angle of the ray (for entity rendering)
    pub ray_angle: f32,
    /// Position from which the ray was cast
    pub ray_start: Position,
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

        // Start from player's exact position (use floats)
        let ray_x = start_pos.x as f32 + 0.5; // Center of tile
        let ray_y = start_pos.y as f32 + 0.5;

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
            let dist = (ray_x - map_x as f32) * delta_dist_x;
            (-1, dist)
        } else {
            let dist = (map_x as f32 + 1.0 - ray_x) * delta_dist_x;
            (1, dist)
        };

        let (step_y, mut side_dist_y) = if ray_dir_y < 0.0 {
            let dist = (ray_y - map_y as f32) * delta_dist_y;
            (-1, dist)
        } else {
            let dist = (map_y as f32 + 1.0 - ray_y) * delta_dist_y;
            (1, dist)
        };

        let mut hit = false;
        let mut is_vertical = false;
        let max_distance = 20.0;
        let mut distance = 0.0;

        // DDA loop
        while !hit {
            if side_dist_x < side_dist_y {
                side_dist_x += delta_dist_x;
                map_x += step_x;
                is_vertical = true;
            } else {
                side_dist_y += delta_dist_y;
                map_y += step_y;
                is_vertical = false;
            }

            // Check if ray has hit a wall
            let pos = Position::new(map_x, map_y);
            if !map.in_bounds(pos) || !map.is_walkable(pos) {
                hit = true;
            }
            
            // Calculate distance after determining hit
            if is_vertical {
                distance = side_dist_x - delta_dist_x;
            } else {
                distance = side_dist_y - delta_dist_y;
            }
            
            if distance >= max_distance {
                break;
            }
        }

        // Ensure minimum distance to prevent division by zero
        distance = distance.max(0.1);

        RayHit {
            distance,
            hit_wall: hit,
            hit_position: Position::new(map_x, map_y),
            is_vertical_wall: is_vertical,
            hit_entity: None,
            ray_angle: angle,
            ray_start: start_pos,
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

    /// Casts all rays with entity detection and returns the hit information for each ray.
    pub fn cast_rays_with_entities(
        &self,
        map: &Map,
        player_pos: Position,
        direction: Direction,
        entities: &[&Entity],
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
                let mut hit = self.cast_ray(map, player_pos, ray_angle);
                
                // Check for entities along this ray
                if let Some((entity_idx, entity_dist)) = self.find_entity_in_ray(
                    entities,
                    player_pos,
                    ray_angle,
                    hit.distance,
                ) {
                    // Entity is closer than wall, so it's visible
                    if entity_dist < hit.distance {
                        hit.hit_entity = Some(entity_idx);
                        hit.distance = entity_dist;
                    }
                }
                
                hit
            })
            .collect()
    }

    /// Finds the closest entity along a ray.
    fn find_entity_in_ray(
        &self,
        entities: &[&Entity],
        player_pos: Position,
        ray_angle: f32,
        max_distance: f32,
    ) -> Option<(usize, f32)> {
        let ray_dir_x = ray_angle.cos();
        let ray_dir_y = ray_angle.sin();

        entities
            .iter()
            .enumerate()
            .filter(|(_, entity)| entity.position != player_pos)
            .filter_map(|(idx, entity)| {
                // Calculate vector from player to entity
                let dx = entity.position.x as f32 + 0.5 - (player_pos.x as f32 + 0.5);
                let dy = entity.position.y as f32 + 0.5 - (player_pos.y as f32 + 0.5);
                let distance = (dx * dx + dy * dy).sqrt();

                if distance > max_distance || distance < 0.1 {
                    return None;
                }

                // Calculate the perpendicular distance from the ray to the entity
                // Using cross product to get perpendicular distance
                let cross = dx * ray_dir_y - dy * ray_dir_x;
                let perp_dist = cross.abs();

                // Entity must be close to the ray (within 0.5 units for a tile)
                if perp_dist < 0.5 {
                    // Also check if entity is in front of the ray (dot product > 0)
                    let dot = dx * ray_dir_x + dy * ray_dir_y;
                    if dot > 0.0 {
                        Some((idx, distance))
                    } else {
                        None
                    }
                } else {
                    None
                }
            })
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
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

    /// Returns the ASCII character for an entity at given distance, line, and ray information.
    pub fn get_entity_char(&self, entity: &Entity, ray: &RayHit, line: usize) -> char {
        // Use entity's ASCII art if available
        if !entity.ascii_art_3d.is_empty() && line < entity.ascii_art_3d.len() {
            let art_line = &entity.ascii_art_3d[line];
            let art_width = art_line.chars().count();
            
            if art_width == 0 {
                return entity.glyph;
            }
            
            // Calculate angle from entity to ray
            let entity_x = entity.position.x as f32 + 0.5;
            let entity_y = entity.position.y as f32 + 0.5;
            let player_x = ray.ray_start.x as f32 + 0.5;
            let player_y = ray.ray_start.y as f32 + 0.5;
            
            // Vector from player to entity
            let dx = entity_x - player_x;
            let dy = entity_y - player_y;
            
            // Angle from player to entity
            let entity_angle = dy.atan2(dx);
            
            // Difference between ray angle and entity angle
            let mut angle_diff = ray.ray_angle - entity_angle;
            
            // Normalize angle difference to [-PI, PI]
            while angle_diff > std::f32::consts::PI {
                angle_diff -= 2.0 * std::f32::consts::PI;
            }
            while angle_diff < -std::f32::consts::PI {
                angle_diff += 2.0 * std::f32::consts::PI;
            }
            
            // Map angle difference to horizontal position in ASCII art
            // Wider spread for entities that appear larger
            let entity_angular_width = 0.5; // Entity appears 0.5 radians wide
            let t = (angle_diff / entity_angular_width + 0.5).clamp(0.0, 1.0);
            let x_pos = (t * art_width as f32) as usize;
            let x_pos = x_pos.min(art_width - 1);
            
            art_line.chars().nth(x_pos).unwrap_or('?')
        } else {
            // Fallback to glyph
            entity.glyph
        }
    }
}

impl Default for Raycaster {
    fn default() -> Self {
        Self::new()
    }
}
