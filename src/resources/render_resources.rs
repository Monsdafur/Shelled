use bevy::prelude::*;

#[derive(Resource)]
pub struct RenderResources {
    pub final_image: Handle<Image>,
}
