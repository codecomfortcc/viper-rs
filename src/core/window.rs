use macroquad::prelude::*;

use crate::core::constants::{ WINDOW_HEIGHT, WINDOW_WIDTH };

pub fn window_conf() -> Conf {
    Conf {
        window_title: "Snake".to_string(),
        window_width: WINDOW_WIDTH,
        window_height: WINDOW_HEIGHT,
        window_resizable: true,
        high_dpi: false,
        sample_count: 4,
        ..Default::default()
    }
}
