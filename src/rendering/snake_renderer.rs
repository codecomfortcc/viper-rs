use macroquad::prelude::*;

use crate::core::constants::TILE_SIZE;
use crate::entities::segment::Segment;
use crate::entities::snake::Snake;
use crate::rendering::sprite_renderer::draw_sprite;
use crate::types::position::Position;
use crate::utils::textures::TextureAssets;

pub fn draw_snake(
    snake: &Snake,
    render_positions: &Vec<Position>,
    prev_body: &Vec<Segment>,
    _move_progress: f32,
    textures: &TextureAssets,
    board_x: f32,
    board_y: f32
) {
    let len = snake.body.len().min(render_positions.len());

    for index in 0..len {
        let pos = render_positions[index];

        let x = board_x + pos.x * TILE_SIZE;

        let y = board_y + pos.y * TILE_SIZE;

        let topology = if index <= 1 { &snake.body } else { prev_body };

        let texture = if index == 0 {
            get_head_texture(topology, textures)
        } else if index == len - 1 {
            get_tail_texture(topology, index, textures)
        } else {
            get_body_texture(topology, index, textures)
        };

        draw_sprite(texture, x, y, TILE_SIZE, TILE_SIZE, 0.0);
    }
}

fn get_head_texture<'a>(body: &Vec<Segment>, textures: &'a TextureAssets) -> &'a Texture2D {
    if body.len() < 2 {
        return &textures.head_right;
    }

    let head = body[0];
    let neck = body[1];

    let dx = head.x - neck.x;
    let dy = head.y - neck.y;

    match (dx, dy) {
        (1, 0) => &textures.head_right,
        (-1, 0) => &textures.head_left,
        (0, 1) => &textures.head_down,
        (0, -1) => &textures.head_up,
        _ => &textures.head_right,
    }
}

fn get_tail_texture<'a>(
    body: &Vec<Segment>,
    index: usize,
    textures: &'a TextureAssets
) -> &'a Texture2D {
    let tail = body[index];
    let before = body[index - 1];

    let dx = tail.x - before.x;
    let dy = tail.y - before.y;

    match (dx, dy) {
        (1, 0) => &textures.tail_right,
        (-1, 0) => &textures.tail_left,
        (0, 1) => &textures.tail_down,
        (0, -1) => &textures.tail_up,
        _ => &textures.tail_right,
    }
}

fn get_body_texture<'a>(
    body: &Vec<Segment>,
    index: usize,
    textures: &'a TextureAssets
) -> &'a Texture2D {
    let prev = body[index - 1];
    let current = body[index];
    let next = body[index + 1];

    let prev_dx = prev.x - current.x;
    let prev_dy = prev.y - current.y;

    let next_dx = next.x - current.x;
    let next_dy = next.y - current.y;

    if prev_dy == 0 && next_dy == 0 {
        return &textures.body_horizontal;
    }

    if prev_dx == 0 && next_dx == 0 {
        return &textures.body_vertical;
    }

    if (prev_dx == -1 && next_dy == -1) || (next_dx == -1 && prev_dy == -1) {
        return &textures.body_topleft;
    }

    if (prev_dx == 1 && next_dy == -1) || (next_dx == 1 && prev_dy == -1) {
        return &textures.body_topright;
    }

    if (prev_dx == -1 && next_dy == 1) || (next_dx == -1 && prev_dy == 1) {
        return &textures.body_bottomleft;
    }

    if (prev_dx == 1 && next_dy == 1) || (next_dx == 1 && prev_dy == 1) {
        return &textures.body_bottomright;
    }

    &textures.body_horizontal
}
