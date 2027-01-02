use bevy::{
    prelude::*,
    window::{PresentMode, WindowResolution},
};

mod components;
mod constants;
mod entities;
mod resources;
mod scenes;
mod systems;
mod utilities;

use crate::{
    resources::{common_assets::CommonAssets, map::*},
    scenes::game_scene::*,
    systems::{map_system::*, player_systems::*},
};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Shelled".into(),
                resolution: WindowResolution::new(960, 512),
                present_mode: PresentMode::Fifo,
                resizable: false,
                ..Default::default()
            }),
            ..Default::default()
        }))
        .add_systems(Startup, (game_scene, tilemap_setup.after(game_scene)))
        .add_systems(
            Update,
            (
                player_controller_system,
                player_gizmos_config_system.after(player_controller_system),
                player_gizmos_system.after(player_gizmos_config_system),
            ),
        )
        .insert_resource({
            let mut map_data = MapInfo::new(UVec2::new(60, 32));
            for i in 0..10 {
                map_data.set_tile(
                    IVec2::new(i + 25, 15),
                    TileInfo {
                        atlas_tile: UVec2::new(1, 0),
                    },
                );
            }
            for i in 0..2 {
                map_data.set_tile(
                    IVec2::new(i + 35, 15),
                    TileInfo {
                        atlas_tile: UVec2::new(1, 1),
                    },
                );
            }
            for i in 0..2 {
                map_data.set_tile(
                    IVec2::new(i + 35, 16),
                    TileInfo {
                        atlas_tile: UVec2::new(1, 0),
                    },
                );
            }
            map_data
        })
        .insert_resource(CommonAssets { tileset: None })
        .insert_resource(MapChunkLayers { solid_layer: None })
        .run();
}
