use bevy::prelude::*;

use crate::resources::map::*;

pub enum PlayerControlMode {}

#[derive(Component)]
pub struct PlayerController {
    // Current surface state of the player shell
    pub surface: Surface,
    // Movement speed
    pub speed: f32,
    // Extension speed
    pub extension_time: f32,
    // Extension limit
    pub extension_limit: f32,
    // Previous extension of player head
    pub previous_extent: f32,
    // Current extension of player head
    pub current_extend: f32,
    // Visual length extending foward from the shell
    pub head_length: f32,
    // Visual length extending backward from the shell
    pub tail_length: f32,
    // Current movement direction to determine head and tail rendering direction
    pub current_direction: i32,
}

#[derive(Component)]
pub struct PlayerState {
    pub extending: bool,
    pub extend_timer: Timer,
}

#[derive(Component)]
pub struct PlayerGizmos {
    pub shell_color: Color,
    pub head_color: Color,
    pub tail_color: Color,
}
