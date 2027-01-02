use bevy::prelude::*;

use crate::constants::constants::TILE_SIZE;

pub enum TileCheckResult {
    Solid,
    Empty,
    OutOfBounds,
}

#[derive(Debug, Copy, Clone)]
pub struct Surface {
    pub tile: IVec2,
    pub down: IVec2,
    pub offset: f32,
}

pub struct SurfaceCalculateDef {
    // The current surface state
    pub surface: Surface,
    // How far to travel along the surface
    pub offset: f32,
    pub ignore_ground: bool,
    // Break limit to avoid infinite loop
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

// Graphics representation of tilemap
#[derive(Resource)]
pub struct MapChunkLayers {
    pub solid_layer: Option<Entity>,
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
        if def.offset == 0.0 {
            return surface;
        }
        surface.offset += def.offset;

        let move_dir = if def.offset.is_sign_positive() { 1 } else { -1 };
        let mut limit = def.limit as i32;
        let half_tile_offset = (TILE_SIZE / 2) as f32;

        /*
         * Keep truncating the surface's offset, move tile and change direction until offset is
         * within -TILE_SIZE / 2 to TILE_SIZE / 2 or until limit is reached
         */
        while surface.offset.abs() > half_tile_offset && limit >= 0 {
            let forward = IVec2::new(-surface.down.y, surface.down.x) * move_dir;

            match self.check_tile(surface.tile, forward) {
                // Wall tile ahead proceed to latch onto the wall
                TileCheckResult::Solid => {
                    surface.offset -= TILE_SIZE as f32 * move_dir as f32;
                    surface.down = forward;
                }

                // No wall
                TileCheckResult::Empty => {
                    let forward_down = forward + surface.down;

                    match self.check_tile(surface.tile, forward_down) {
                        // Floor ahead keeps moving along the original direction
                        TileCheckResult::Solid => {
                            surface.offset -= TILE_SIZE as f32 * move_dir as f32;
                            surface.tile += forward;
                        }

                        // No floor proceed to latch onto the below wall
                        TileCheckResult::Empty => {
                            if def.ignore_ground {
                                surface.offset -= TILE_SIZE as f32 * move_dir as f32;
                                surface.tile += forward;
                            } else {
                                surface.offset -= TILE_SIZE as f32 * move_dir as f32;
                                surface.tile += forward_down;
                                surface.down = -forward;
                            }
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

    fn check_tile(&self, position: IVec2, offset: IVec2) -> TileCheckResult {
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

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn flatten_test() {
        let map = MapInfo::new(UVec2::new(2, 3));
        assert_eq!(map.flatten(IVec2::new(1, 1)), 3);
    }

    #[test]
    fn out_of_bounds_test() {
        let map = MapInfo::new(UVec2::new(2, 2));
        assert!(!map.is_inside(IVec2::new(2, 0)));
    }

    #[test]
    fn check_tile_test() {
        let mut map = MapInfo::new(UVec2::new(6, 5));
        map.set_tile(
            IVec2::new(2, 1),
            TileInfo {
                atlas_tile: UVec2::new(0, 0),
            },
        );

        let tile_solid = match map.check_tile(IVec2::new(0, 0), IVec2::new(2, 1)) {
            TileCheckResult::Solid => true,
            TileCheckResult::Empty => false,
            TileCheckResult::OutOfBounds => false,
        };
        let tile_empty = match map.check_tile(IVec2::new(0, 0), IVec2::new(1, 0)) {
            TileCheckResult::Solid => false,
            TileCheckResult::Empty => true,
            TileCheckResult::OutOfBounds => false,
        };
        let tile_out_of_bounds = match map.check_tile(IVec2::new(0, 0), IVec2::new(6, 0)) {
            TileCheckResult::Solid => false,
            TileCheckResult::Empty => false,
            TileCheckResult::OutOfBounds => true,
        };

        assert!(tile_solid);
        assert!(tile_empty);
        assert!(tile_out_of_bounds);
    }

    #[test]
    fn surface_wall_test() {
        let mut map = MapInfo::new(UVec2::new(6, 5));
        map.set_tile(
            IVec2::new(0, 1),
            TileInfo {
                atlas_tile: UVec2::new(0, 0),
            },
        );
        map.set_tile(
            IVec2::new(0, 2),
            TileInfo {
                atlas_tile: UVec2::new(0, 0),
            },
        );
        map.set_tile(
            IVec2::new(1, 1),
            TileInfo {
                atlas_tile: UVec2::new(0, 0),
            },
        );
        map.set_tile(
            IVec2::new(2, 1),
            TileInfo {
                atlas_tile: UVec2::new(0, 0),
            },
        );
        map.set_tile(
            IVec2::new(2, 2),
            TileInfo {
                atlas_tile: UVec2::new(0, 0),
            },
        );

        let surface = map.calculate_surface(SurfaceCalculateDef {
            surface: Surface {
                tile: IVec2::new(1, 2),
                down: IVec2::new(0, -1),
                offset: 0.0,
            },
            offset: 8.0,
            ignore_ground: false,
            limit: 4,
        });

        let surface_reverse = map.calculate_surface(SurfaceCalculateDef {
            surface: Surface {
                tile: IVec2::new(1, 2),
                down: IVec2::new(0, -1),
                offset: 0.0,
            },
            offset: -8.0,
            ignore_ground: false,
            limit: 4,
        });

        assert_eq!(surface.tile, IVec2::new(1, 2));
        assert_eq!(surface.down, IVec2::new(1, 0));
        assert!(surface.offset.abs() < 0.001);

        assert_eq!(surface_reverse.tile, IVec2::new(1, 2));
        assert_eq!(surface_reverse.down, IVec2::new(-1, 0));
        assert!(surface_reverse.offset.abs() < 0.001);
    }

    #[test]
    fn surface_floor_test() {
        let mut map = MapInfo::new(UVec2::new(6, 5));
        map.set_tile(
            IVec2::new(0, 1),
            TileInfo {
                atlas_tile: UVec2::new(0, 0),
            },
        );
        map.set_tile(
            IVec2::new(1, 1),
            TileInfo {
                atlas_tile: UVec2::new(0, 0),
            },
        );
        map.set_tile(
            IVec2::new(2, 1),
            TileInfo {
                atlas_tile: UVec2::new(0, 0),
            },
        );

        let surface = map.calculate_surface(SurfaceCalculateDef {
            surface: Surface {
                tile: IVec2::new(1, 2),
                down: IVec2::new(0, -1),
                offset: 0.0,
            },
            offset: 8.0,
            ignore_ground: false,
            limit: 4,
        });

        let surface_reverse = map.calculate_surface(SurfaceCalculateDef {
            surface: Surface {
                tile: IVec2::new(1, 2),
                down: IVec2::new(0, -1),
                offset: 0.0,
            },
            offset: -8.0,
            ignore_ground: false,
            limit: 4,
        });

        assert_eq!(surface.tile, IVec2::new(2, 2));
        assert_eq!(surface.down, IVec2::new(0, -1));
        assert!(surface.offset.abs() < 0.001);

        assert_eq!(surface_reverse.tile, IVec2::new(0, 2));
        assert_eq!(surface_reverse.down, IVec2::new(0, -1));
        assert!(surface_reverse.offset.abs() < 0.001);
    }

    #[test]
    fn surface_cliff_test() {
        let mut map = MapInfo::new(UVec2::new(6, 5));
        map.set_tile(
            IVec2::new(1, 1),
            TileInfo {
                atlas_tile: UVec2::new(0, 0),
            },
        );

        let surface = map.calculate_surface(SurfaceCalculateDef {
            surface: Surface {
                tile: IVec2::new(1, 2),
                down: IVec2::new(0, -1),
                offset: 0.0,
            },
            offset: 8.0,
            ignore_ground: false,
            limit: 4,
        });

        let surface_reverse = map.calculate_surface(SurfaceCalculateDef {
            surface: Surface {
                tile: IVec2::new(1, 2),
                down: IVec2::new(0, -1),
                offset: 0.0,
            },
            offset: -8.0,
            ignore_ground: false,
            limit: 4,
        });

        assert_eq!(surface.tile, IVec2::new(2, 1));
        assert_eq!(surface.down, IVec2::new(-1, 0));
        assert!(surface.offset.abs() < 0.001);

        assert_eq!(surface_reverse.tile, IVec2::new(0, 1));
        assert_eq!(surface_reverse.down, IVec2::new(1, 0));
        assert!(surface_reverse.offset.abs() < 0.001);
    }
}
