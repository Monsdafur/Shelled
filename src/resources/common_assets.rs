use bevy::prelude::*;

#[derive(Resource)]
pub struct CommonAssets {
    pub tileset: Option<Handle<Image>>,
}
