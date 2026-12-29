use bevy::prelude::*;

use crate::components::player_components::*;

pub struct PlayerDef {
    pub tile: IVec2,
}

pub fn spawn_player(mut commands: Commands, def: &PlayerDef) {
    commands.spawn((
        Transform::from_xyz(0.0, 0.0, 0.0),
        PlayerController { tile: def.tile },
        PlayerGizmos {
            shell_color: Color::srgb_u8(255, 255, 255),
        },
    ));
}
