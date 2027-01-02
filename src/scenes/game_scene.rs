use bevy::{
    camera::{RenderTarget, visibility::RenderLayers},
    image::{ImageArrayLayout, ImageLoaderSettings, ImageSampler},
    prelude::*,
    render::render_resource::TextureFormat,
};

use crate::resources::common_assets::*;
use crate::resources::render_resources::*;

use crate::entities::player::*;

fn create_final_render_image(
    mut image_assets: ResMut<Assets<Image>>,
    dimension: UVec2,
) -> Handle<Image> {
    let mut image = Image::new_target_texture(
        dimension.x,
        dimension.y,
        TextureFormat::Rgba8UnormSrgb,
        None,
    );
    image.sampler = ImageSampler::nearest();
    image_assets.add(image)
}

pub fn game_scene(
    mut commands: Commands,
    image_assets: ResMut<Assets<Image>>,
    mut common_assets: ResMut<CommonAssets>,
    assets: Res<AssetServer>,
) {
    // Setup resources
    common_assets.tileset = Some(
        assets
            .load_builder()
            .with_settings(|settings: &mut ImageLoaderSettings| {
                settings.array_layout = Some(ImageArrayLayout::GridSize {
                    tile_width_pixels: 8,
                    tile_height_pixels: 8,
                });
            })
            .load("textures/tileset.png"),
    );
    let final_image = create_final_render_image(image_assets, UVec2::new(480, 256));

    // Spawn main camera
    commands.spawn((
        Camera2d,
        Msaa::Off,
        Camera {
            order: -1,
            clear_color: ClearColorConfig::Custom(Color::srgb_u8(15, 15, 15)),
            ..Default::default()
        },
        RenderTarget::Image(final_image.clone().into()),
        RenderLayers::layer(1),
    ));

    // Spawn final camera
    commands.spawn((
        Camera2d,
        Msaa::Off,
        Camera {
            order: 0,
            clear_color: ClearColorConfig::Custom(Color::srgb_u8(0, 0, 0)),
            ..Default::default()
        },
        RenderLayers::layer(0),
    ));

    // Spawn final screen sprite
    commands.spawn((
        Sprite {
            image: final_image.clone().into(),
            custom_size: Some(Vec2::new(960.0, 512.0)),
            ..Default::default()
        },
        RenderLayers::layer(0),
    ));

    // Setup render resources
    commands.insert_resource(RenderResources {
        final_image: final_image.clone().into(),
    });

    // Spawn player
    spawn_player(
        commands,
        &PlayerDef {
            tile: IVec2::new(27, 16),
            extend_time: 2.0,
        },
    );
}
