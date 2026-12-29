use bevy::{camera::visibility::RenderLayers, prelude::*, sprite_render::TilemapChunk};

use crate::{components::player_components::*, constants::constants::TILE_SIZE, resources::map::*};

pub fn player_gizmos_config_system(mut gizmos_store: ResMut<GizmoConfigStore>) {
    let (config, _) = gizmos_store.config_mut::<DefaultGizmoConfigGroup>();
    config.line.width = 0.5;
    config.render_layers = RenderLayers::layer(1);
}

pub fn player_gizmos_system(
    mut gizmos: Gizmos,
    player_query: Query<(&PlayerGizmos, &PlayerController)>,
    tilemap_chunk_query: Query<(&TilemapChunk, &GlobalTransform)>,
    map_chunk_layers: Res<MapChunkLayers>,
) {
    let solid_layer_entity = match map_chunk_layers.solid_layer {
        Some(e) => e,
        None => {
            return;
        }
    };

    let (tilemap_chunk, tilemap_transform) = match tilemap_chunk_query.get(solid_layer_entity) {
        Ok(s) => s,
        Err(_) => {
            return;
        }
    };

    for player in &player_query {
        let (player_gizmos, player_controller) = player;
        let local_position = tilemap_chunk
            .calculate_tile_transform(player_controller.tile.as_uvec2())
            .translation;
        let world_position = tilemap_transform.transform_point(local_position);

        gizmos.rect_2d(
            Isometry2d::from_xy(world_position.x, world_position.y),
            Vec2::splat(TILE_SIZE as f32),
            player_gizmos.shell_color,
        );
    }
}
