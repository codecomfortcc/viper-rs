use crate::types::rect::Rect;

pub fn centered_rect(
    width: f32,
    height: f32,

    screen_width: f32,
    screen_height: f32
) -> Rect {
    Rect::new(
        (screen_width - width) / 2.0,

        (screen_height - height) / 2.0,

        width,
        height
    )
}
