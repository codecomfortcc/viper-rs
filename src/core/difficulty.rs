use crate::core::constants::{ INITIAL_MOVE_DELAY, MIN_MOVE_DELAY };

pub fn get_move_delay(snake_length: usize) -> f64 {
    let delay = INITIAL_MOVE_DELAY - (snake_length as f64) * 0.003;

    delay.max(MIN_MOVE_DELAY)
}
