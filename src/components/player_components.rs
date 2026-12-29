use bevy::prelude::*;

#[derive(Component)]
pub struct PlayerController {
    pub tile: IVec2,
}

#[derive(Component)]
pub struct PlayerGizmos {
    pub shell_color: Color,
}
