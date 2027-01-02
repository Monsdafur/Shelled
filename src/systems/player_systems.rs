use bevy::{camera::visibility::RenderLayers, prelude::*, sprite_render::TilemapChunk};

use crate::{
    components::player_components::*, constants::constants::*, resources::map::*,
    utilities::utilities::ease_out,
};

fn draw_at_surface(
    gizmos: &mut Gizmos,
    size: f32,
    surface: Surface,
    tilemap_chunk: &TilemapChunk,
    tilemap_transform: &GlobalTransform,
    color: Color,
) {
    let local_position = tilemap_chunk
        .calculate_tile_transform(surface.tile.as_uvec2())
        .translation;
    let world_position = tilemap_transform.transform_point(local_position);
    let down = surface.down.as_vec2().extend(0.0);
    let forward = Vec3::new(-down.y, down.x, down.z);
    let position = world_position + forward * surface.offset + (down * TILE_SIZE as f32 * 0.5);

    gizmos.rect_2d(
        Isometry2d::from_xy(position.x, position.y),
        Vec2::splat(size),
        color,
    );
}

pub fn player_gizmos_config_system(mut gizmos_store: ResMut<GizmoConfigStore>) {
    let (config, _) = gizmos_store.config_mut::<DefaultGizmoConfigGroup>();
    config.line.width = 1.0;
    config.render_layers = RenderLayers::layer(1);
}

pub fn player_gizmos_system(
    mut gizmos: Gizmos,
    map_info: Res<MapInfo>,
    player_query: Query<(&PlayerGizmos, &PlayerController, &PlayerData)>,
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
        let (player_gizmos, player_controller, player_data) = player;
        // Draw player shell
        draw_at_surface(
            &mut gizmos,
            TILE_SIZE as f32,
            player_controller.surface,
            tilemap_chunk,
            tilemap_transform,
            player_gizmos.shell_color,
        );

        // Draw player head
        let head_surface = map_info.calculate_surface(SurfaceCalculateDef {
            surface: player_controller.surface,
            offset: (player_controller.head_length + player_controller.current_extend)
                * player_data.current_direction as f32,
            ignore_ground: match player_data.state {
                PlayerState::Extending => true,
                PlayerState::Retracting => true,
                _ => false,
            },
            limit: 4,
        });
        draw_at_surface(
            &mut gizmos,
            TILE_SIZE as f32 * 0.5,
            head_surface,
            tilemap_chunk,
            tilemap_transform,
            player_gizmos.head_color,
        );

        // Draw player tail
        let tail_surface = map_info.calculate_surface(SurfaceCalculateDef {
            surface: player_controller.surface,
            offset: -player_controller.tail_length * player_data.current_direction as f32,
            ignore_ground: false,
            limit: 4,
        });
        draw_at_surface(
            &mut gizmos,
            TILE_SIZE as f32 * 0.5,
            tail_surface,
            tilemap_chunk,
            tilemap_transform,
            player_gizmos.tail_color,
        );
    }
}

pub fn player_controller_system(
    time: Res<Time>,
    button_input: Res<ButtonInput<KeyCode>>,
    map_info: Res<MapInfo>,
    mut player_query: Query<(&mut PlayerController, &mut PlayerData)>,
) {
    for (mut controller, mut data) in &mut player_query {
        if data.state == PlayerState::Moving {
            let mut direction: i32 = 0;
            // Movement controls
            if button_input.pressed(KeyCode::ArrowLeft) {
                direction -= 1;
            }
            if button_input.pressed(KeyCode::ArrowRight) {
                direction += 1;
            }
            data.current_direction = if direction != 0 {
                direction
            } else {
                data.current_direction
            };
            controller.surface = map_info.calculate_surface(SurfaceCalculateDef {
                surface: controller.surface.clone(),
                offset: controller.speed * time.delta_secs() * direction as f32,
                ignore_ground: false,
                limit: 4,
            });
        }

        // Latch and extent controls
        if button_input.just_pressed(KeyCode::Space) {
            data.state = PlayerState::Extending;
            data.extend_timer.reset();
            controller.previous_extent = controller.current_extend;
        }
        if button_input.just_released(KeyCode::Space) {
            data.state = PlayerState::Retracting;
            data.extend_timer.reset();
            controller.previous_extent = controller.current_extend;
        }

        match data.state {
            PlayerState::Extending => {
                data.extend_timer.tick(time.delta());
                let p = data.extend_timer.elapsed_secs() / controller.extension_time;
                controller.current_extend = controller
                    .previous_extent
                    .lerp(controller.extension_limit, ease_out(p));
            }
            PlayerState::Retracting => {
                data.extend_timer.tick(time.delta());
                let p = data.extend_timer.elapsed_secs() / controller.extension_time;
                controller.current_extend = controller.previous_extent.lerp(0.0, ease_out(p));
                if data.extend_timer.is_finished() {
                    data.state = PlayerState::Moving;
                }
            }
            PlayerState::Moving => {}
        }

        controller.current_extend = controller
            .current_extend
            .clamp(0.0, controller.extension_limit);
    }
}
