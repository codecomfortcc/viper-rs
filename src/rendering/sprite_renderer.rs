use macroquad::prelude::*;

pub fn draw_sprite(texture: &Texture2D, x: f32, y: f32, width: f32, height: f32, rotation: f32) {
    draw_texture_ex(texture, x, y, WHITE, DrawTextureParams {
        dest_size: Some(vec2(width, height)),
        rotation,
        ..Default::default()
    });
}
