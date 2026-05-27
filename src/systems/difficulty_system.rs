use crate::core::difficulty::get_move_delay;

pub fn movement_delay(snake_length: usize) -> f64 {
    get_move_delay(snake_length)
}
