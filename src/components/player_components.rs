use bevy::prelude::*;

use crate::resources::map::*;

#[derive(Component)]
pub struct PlayerController {
    pub surface: Surface,
    pub speed: f32,
}

#[derive(Component)]
pub struct PlayerGizmos {
    pub shell_color: Color,
}
