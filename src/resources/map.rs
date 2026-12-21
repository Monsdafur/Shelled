use bevy::prelude::*;

use crate::constants::constants::TILE_SIZE;

pub enum TileCheckResult {
    Solid,
    Empty,
    OutOfBounds,
}

pub struct Surface {
    pub tile: IVec2,
    pub down: IVec2,
    pub offset: f32,
}

pub struct SurfaceCalculateDef {
    pub surface: Surface,
    pub offset: f32,
    pub reverse: bool,
    pub limit: u32,
}

#[derive(Clone, Copy)]
pub struct TileInfo {
    pub atlas_tile: UVec2,
}

#[derive(Resource)]
pub struct MapInfo {
    pub dimension: UVec2,
    pub tiles: Vec<Option<TileInfo>>,
}

impl MapInfo {
    pub fn new(dimension: UVec2) -> Self {
        Self {
            dimension: dimension,
            tiles: vec![None; dimension.element_product() as usize],
        }
    }

    pub fn get_tile(&self, position: IVec2) -> Option<TileInfo> {
        if self.is_inside(position) {
            self.tiles[self.flatten(position)]
        } else {
            None
        }
    }

    pub fn set_tile(&mut self, position: IVec2, data: TileInfo) {
        if !self.is_inside(position) {
            return;
        }
        let index = self.flatten(position);
        self.tiles[index] = Some(data);
    }

    pub fn flatten(&self, position: IVec2) -> usize {
        (self.dimension.x as i32 * position.y + position.x) as usize
    }

    pub fn calculate_surface(&self, def: SurfaceCalculateDef) -> Surface {
        let mut surface = def.surface;
        if def.offset <= 0.0 {
            return surface;
        }

        let move_dir: i32 = if def.reverse { -1 } else { 1 };
        let mut limit: i32 = def.limit as i32;
        let half_tile_offset = (TILE_SIZE / 2) as f32;

        /*
         * Keep truncating the surface's offset, move tile and change direction until offset is
         * within -TILE_SIZE / 2 to TILE_SIZE / 2 or until limit is reached
         */
        while surface.offset.abs() <= half_tile_offset && limit >= 0 {
            let forward = IVec2::new(surface.down.y, -surface.down.x) * move_dir;

            match self.check_neighbor_tile(surface.tile, forward) {
                // Wall tile ahead proceed to latch onto the wall
                TileCheckResult::Solid => {
                    surface.offset -= (TILE_SIZE as i32 * move_dir) as f32;
                    surface.down = forward;
                }

                // No wall
                TileCheckResult::Empty => {
                    let forward_down = forward + surface.down;

                    match self.check_neighbor_tile(surface.tile, forward_down) {
                        // Floor ahead keeps moving along the original direction
                        TileCheckResult::Solid => {
                            surface.offset -= (TILE_SIZE as i32 * move_dir) as f32;
                            surface.tile += forward;
                        }

                        // No floor proceed to latch onto the below wall
                        TileCheckResult::Empty => {
                            surface.offset -= (TILE_SIZE as i32 * move_dir) as f32;
                            surface.tile += forward_down;
                            surface.down = -forward;
                        }

                        // Out of bounds clamp the offset to -TILE_SIZE / 2 to TILE_SIZE / 2 range
                        TileCheckResult::OutOfBounds => {
                            surface.offset =
                                surface.offset.clamp(-half_tile_offset, half_tile_offset);
                        }
                    }
                }

                // Out of bounds clamp the offset to -TILE_SIZE / 2 to TILE_SIZE / 2 range
                TileCheckResult::OutOfBounds => {
                    surface.offset = surface.offset.clamp(-half_tile_offset, half_tile_offset);
                }
            }

            limit -= 1;
        }

        surface
    }

    fn is_inside(&self, position: IVec2) -> bool {
        position.x >= 0
            && position.y >= 0
            && position.x < self.dimension.x as i32
            && position.y < self.dimension.y as i32
    }

    fn check_neighbor_tile(&self, position: IVec2, offset: IVec2) -> TileCheckResult {
        let neighbor = position + offset;
        if !self.is_inside(neighbor) {
            TileCheckResult::OutOfBounds
        } else {
            if let Some(_) = self.get_tile(neighbor) {
                TileCheckResult::Solid
            } else {
                TileCheckResult::Empty
            }
        }
    }
}
