use macroquad::prelude::*;

use crate::ui::responsive::{ center_x, center_y };

pub fn draw_pause_overlay() {
    draw_rectangle(
        0.0,
        0.0,

        screen_width(),
        screen_height(),

        Color::new(0.0, 0.0, 0.0, 0.5)
    );

    draw_text(
        "PAUSED",

        center_x(220.0),

        center_y(40.0),

        60.0,

        YELLOW
    );

    draw_text(
        "Press ESC To Continue",

        center_x(380.0),

        center_y(-30.0),

        35.0,

        WHITE
    );
}
