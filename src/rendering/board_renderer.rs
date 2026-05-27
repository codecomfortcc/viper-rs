use macroquad::prelude::*;

use crate::core::constants::{ GRID_HEIGHT, GRID_WIDTH, TILE_SIZE };
use crate::rendering::theme::{ BOARD_COLOR, BORDER_COLOR, GRID_COLOR };
use crate::ui::responsive::board_position;

pub fn draw_board(shake_x: f32, shake_y: f32) -> (f32, f32) {
    let (bx, by) = board_position();
    let board_x = bx + shake_x;
    let board_y = by + shake_y;
    let board_width = (GRID_WIDTH as f32) * TILE_SIZE;
    let board_height = (GRID_HEIGHT as f32) * TILE_SIZE;

    draw_rectangle(board_x, board_y, board_width, board_height, BOARD_COLOR);

    for x in 0..=GRID_WIDTH {
        let line_x = board_x + (x as f32) * TILE_SIZE;
        draw_line(line_x, board_y, line_x, board_y + board_height, 1.0, GRID_COLOR);
    }
    for y in 0..=GRID_HEIGHT {
        let line_y = board_y + (y as f32) * TILE_SIZE;
        draw_line(board_x, line_y, board_x + board_width, line_y, 1.0, GRID_COLOR);
    }

    draw_rectangle_lines(board_x, board_y, board_width, board_height, 4.0, BORDER_COLOR);
    (board_x, board_y)
}
