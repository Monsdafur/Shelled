use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use bevy::sprite_render::{TileData, TilemapChunk, TilemapChunkTileData};

use crate::constants::constants::*;
use crate::resources::{common_assets::*, map::*};

pub fn tilemap_setup(
    mut commands: Commands,
    common_assets: Res<CommonAssets>,
    map_info: Res<MapInfo>,
    mut map_chunk_layers: ResMut<MapChunkLayers>,
) {
    let mut tile_data: Vec<Option<TileData>> =
        vec![None; map_info.dimension.element_product() as usize];
    for x in 0..(map_info.dimension.x as i32) {
        for y in 0..(map_info.dimension.y as i32) {
            let index = map_info.flatten(IVec2::new(x, y));
            if let Some(tile_info) = map_info.get_tile(IVec2::new(x, y)) {
                tile_data[index] = Some(TileData {
                    tileset_index: (16 * tile_info.atlas_tile.y + tile_info.atlas_tile.x) as u16,
                    ..Default::default()
                });
            }
        }
    }

    if let Some(tileset) = common_assets.tileset.as_ref() {
        map_chunk_layers.solid_layer = Some(
            commands
                .spawn((
                    TilemapChunk {
                        chunk_size: map_info.dimension,
                        tile_display_size: UVec2::splat(TILE_SIZE),
                        tileset: tileset.clone().into(),
                        ..Default::default()
                    },
                    TilemapChunkTileData(tile_data),
                    RenderLayers::layer(1),
                ))
                .id(),
        );
    }
}
