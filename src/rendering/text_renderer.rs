use macroquad::prelude::*;

pub fn draw_text_centered(text: &str, x: f32, y: f32, size: f32, color: Color) {
    let dimensions = measure_text(text, None, size as u16, 1.0);
    draw_text(text, x - dimensions.width / 2.0, y, size, color);
}

pub fn draw_text_shadow(text: &str, x: f32, y: f32, size: f32, color: Color) {
    draw_text(text, x + 2.0, y + 2.0, size, BLACK);

    draw_text(text, x, y, size, color);
}
