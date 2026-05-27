use crate::types::rect::Rect;

pub fn point_in_rect(
    x: f32,
    y: f32,

    rect: &Rect
) -> bool {
    x >= rect.position.x &&
        x <= rect.position.x + rect.size.width &&
        y >= rect.position.y &&
        y <= rect.position.y + rect.size.height
}
