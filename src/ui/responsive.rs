use macroquad::prelude::*;

use crate::core::constants::*;

const HUD_HEIGHT: f32 = 100.0;

pub fn board_position() -> (f32, f32) {
    let board_width = (GRID_WIDTH as f32) * TILE_SIZE;
    let board_height = (GRID_HEIGHT as f32) * TILE_SIZE;

    let available_height = screen_height() - HUD_HEIGHT;

    let x = (screen_width() - board_width) / 2.0;
    let y = HUD_HEIGHT + (available_height - board_height) / 2.0;

    (x, y)
}

pub fn center_x(width: f32) -> f32 {
    (screen_width() - width) / 2.0
}

pub fn center_y(height: f32) -> f32 {
    (screen_height() - height) / 2.0
}
