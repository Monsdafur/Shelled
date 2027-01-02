use std::time::Duration;

use bevy::prelude::*;

use crate::components::player_components::*;
use crate::resources::map::*;

pub struct PlayerDef {
    pub tile: IVec2,
    pub extend_time: f32,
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
            speed: 36.0,
            extension_time: def.extend_time,
            extension_limit: 20.0,
            previous_extent: 0.0,
            current_extend: 0.0,
            head_length: 12.0,
            tail_length: 6.0,
        },
        PlayerData {
            state: PlayerState::Moving,
            current_direction: 1,
            extend_timer: Timer::new(Duration::from_secs_f32(def.extend_time), TimerMode::Once),
        },
        PlayerGizmos {
            shell_color: Color::srgb_u8(255, 255, 0),
            head_color: Color::srgb_u8(255, 0, 0),
            tail_color: Color::srgb_u8(255, 255, 255),
        },
    ));
}
