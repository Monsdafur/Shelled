use bevy::prelude::*;

#[derive(Clone, Copy)]
pub struct TileInfo {
    pub atlas_tile: UVec2,
}

#[derive(Resource)]
pub struct MapInfo {
    pub dimension: UVec2,
    pub tiles: Vec<Option<TileInfo>>,
}

#[derive(Resource)]
pub struct TilemapLayers {
    ground: Entity,
}

impl MapInfo {
    pub fn new(dimension: UVec2) -> Self {
        Self {
            dimension: dimension,
            tiles: vec![None; dimension.element_product() as usize],
        }
    }

    pub fn get_tile(&self, position: UVec2) -> Option<TileInfo> {
        if self.is_inside(position) {
            self.tiles[self.flatten(position)]
        } else {
            None
        }
    }

    pub fn set_tile(&mut self, position: UVec2, data: TileInfo) {
        if !self.is_inside(position) {
            return;
        }
        let index = self.flatten(position);
        self.tiles[index] = Some(data);
    }

    pub fn flatten(&self, position: UVec2) -> usize {
        (self.dimension.x * position.y + position.x) as usize
    }

    fn is_inside(&self, position: UVec2) -> bool {
        position.x < self.dimension.x && position.y < self.dimension.y
    }
}
