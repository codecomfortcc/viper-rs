use macroquad::prelude::*;

pub fn pressed(key: KeyCode) -> bool {
    is_key_pressed(key)
}

pub fn down(key: KeyCode) -> bool {
    is_key_down(key)
}
