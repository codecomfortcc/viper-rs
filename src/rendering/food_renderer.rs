use macroquad::prelude::*;

use crate::core::constants::TILE_SIZE;
use crate::entities::food::Food;
use crate::rendering::sprite_renderer::draw_sprite;

pub fn draw_food(food: &Food, texture: &Texture2D, board_x: f32, board_y: f32) {
    let x = board_x + (food.position.x as f32) * TILE_SIZE;
    let y = board_y + (food.position.y as f32) * TILE_SIZE;
    let size = TILE_SIZE * food.scale;
    let offset = (size - TILE_SIZE) / 2.0;

    draw_sprite(texture, x - offset, y - offset, size, size, 0.0);
}
