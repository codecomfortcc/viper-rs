use crate::types::position::Position;

use crate::types::size::Size;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rect {
    pub position: Position,

    pub size: Size,
}

impl Rect {
    pub fn new(
        x: f32,
        y: f32,

        width: f32,
        height: f32
    ) -> Self {
        Self {
            position: Position::new(x, y),

            size: Size::new(width, height),
        }
    }

    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.position.x &&
            x <= self.position.x + self.size.width &&
            y >= self.position.y &&
            y <= self.position.y + self.size.height
    }
}
