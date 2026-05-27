#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Segment {
    pub x: i32,
    pub y: i32,
    pub render_x: f32,
    pub render_y: f32,
}

impl Segment {
    pub fn new(x: i32, y: i32) -> Self {
        Self {
            x,
            y,
            render_x: x as f32,
            render_y: y as f32,
        }
    }

    pub fn target_x(&self) -> f32 {
        self.x as f32
    }

    pub fn target_y(&self) -> f32 {
        self.y as f32
    }
}
