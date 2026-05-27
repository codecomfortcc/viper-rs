use crate::entities::segment::Segment;

pub struct Food {
    pub position: Segment,
    pub scale: f32,
}

impl Food {
    pub fn new(
        x: i32,
        y: i32,
    ) -> Self {
        Self {
            position:
                Segment::new(x, y),

            scale: 1.0,
        }
    }
}
