use macroquad::prelude::*;
use crate::entities::direction::Direction;
use crate::entities::snake::Snake;
use crate::input::input_buffer::InputBuffer;
use crate::input::keybinds::Keybinds;

pub fn handle_input(snake: &Snake, input_buffer: &mut InputBuffer) {
    let keybinds = Keybinds::default();
    let current_direction = snake.direction;

    if is_key_pressed(keybinds.up) || is_key_pressed(KeyCode::Up) {
        if current_direction != Direction::Down {
            input_buffer.push(Direction::Up);
        }
    }

    if is_key_pressed(keybinds.down) || is_key_pressed(KeyCode::Down) {
        if current_direction != Direction::Up {
            input_buffer.push(Direction::Down);
        }
    }

    if is_key_pressed(keybinds.left) || is_key_pressed(KeyCode::Left) {
        if current_direction != Direction::Right {
            input_buffer.push(Direction::Left);
        }
    }

    if is_key_pressed(keybinds.right) || is_key_pressed(KeyCode::Right) {
        if current_direction != Direction::Left {
            input_buffer.push(Direction::Right);
        }
    }
}
