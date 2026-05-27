use crate::entities::direction::Direction;
use crate::entities::segment::Segment;

pub struct Snake {
    pub body: Vec<Segment>,
    pub direction: Direction,
}

impl Snake {
    pub fn new() -> Self {
        Self {
            body: vec![
                Segment::new(10, 10),
                Segment::new(9, 10),
                Segment::new(8, 10)
            ],

            direction: Direction::Right,
        }
    }

    pub fn head(&self) -> Segment {
        self.body[0]
    }

    pub fn len(&self) -> usize {
        self.body.len()
    }

    pub fn is_empty(&self) -> bool {
        self.body.is_empty()
    }
}
