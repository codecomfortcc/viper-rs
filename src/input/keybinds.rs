use macroquad::prelude::*;

pub struct Keybinds {
    pub up: KeyCode,

    pub down: KeyCode,

    pub left: KeyCode,

    pub right: KeyCode,

    pub pause: KeyCode,

    pub restart: KeyCode,
}

impl Default for Keybinds {
    fn default() -> Self {
        Self {
            up: KeyCode::W,

            down: KeyCode::S,

            left: KeyCode::A,

            right: KeyCode::D,

            pause: KeyCode::Escape,

            restart: KeyCode::R,
        }
    }
}
