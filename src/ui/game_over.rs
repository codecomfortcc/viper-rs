use macroquad::prelude::*;

use crate::ui::responsive::{
    center_x,
    center_y,
};

pub fn draw_game_over() {
    draw_rectangle(
        0.0,
        0.0,

        screen_width(),
        screen_height(),

        Color::new(
            0.0,
            0.0,
            0.0,
            0.65,
        ),
    );

    draw_text(
        "GAME OVER",

        center_x(350.0),

        center_y(20.0),

        70.0,

        RED,
    );

    draw_text(
        "Press R To Restart",

        center_x(340.0),

        center_y(-50.0),

        35.0,

        WHITE,
    );
}
