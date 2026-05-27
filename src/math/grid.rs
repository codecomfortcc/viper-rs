use crate::core::constants::*;

pub fn grid_to_world(x: f32, y: f32) -> (f32, f32) {
    (x * TILE_SIZE, y * TILE_SIZE)
}
