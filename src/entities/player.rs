use bevy::prelude::*;

use crate::components::player_components::*;
use crate::resources::map::*;

pub struct PlayerDef {
    pub tile: IVec2,
}

pub fn spawn_player(mut commands: Commands, def: &PlayerDef) {
    commands.spawn((
        Transform::from_xyz(0.0, 0.0, 0.0),
        PlayerController {
            surface: Surface {
                tile: def.tile,
                down: IVec2::new(0, -1),
                offset: 0.0,
            },
            speed: 12.0,
        },
        PlayerGizmos {
            shell_color: Color::srgb_u8(255, 255, 255),
        },
    ));
}
