use bevy::prelude::*;

use crate::resources::map::*;

#[derive(Component)]
pub struct PlayerController {
    pub surface: Surface,
    pub speed: f32,
    pub head_length: f32,
    pub tail_length: f32,
    pub current_direction: i32,
}

#[derive(Component)]
pub struct PlayerGizmos {
    pub shell_color: Color,
    pub head_color: Color,
    pub tail_color: Color,
}
