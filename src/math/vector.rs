#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Vector2 {
    pub x: f32,

    pub y: f32,
}

impl Vector2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn zero() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
        }
    }

    pub fn add(&self, other: Vector2) -> Self {
        Self {
            x: self.x + other.x,

            y: self.y + other.y,
        }
    }

    pub fn scale(&self, value: f32) -> Self {
        Self {
            x: self.x * value,

            y: self.y * value,
        }
    }
}
