use macroquad::prelude::*;

use crate::data::score::Score;

pub fn draw_hud(score: &Score) {
    draw_text(&format!("Score: {}", score.current), 40.0, 42.0, 32.0, WHITE);

    draw_text(&format!("High Score: {}", score.high_score), 40.0, 74.0, 24.0, GRAY);
}
