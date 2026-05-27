use std::collections::VecDeque;

use crate::entities::direction::Direction;

pub struct InputBuffer {
    pub queue: VecDeque<Direction>,
}

impl InputBuffer {
    pub fn new() -> Self {
        Self {
            queue: VecDeque::new(),
        }
    }

    pub fn push(&mut self, direction: Direction) {
    

        if self.queue.len() >= 3 {
            return;
        }

        if let Some(last) = self.queue.back() {
            if *last == direction {
                return;
            }
        }

        self.queue.push_back(direction);
    }

    pub fn pop(&mut self) -> Option<Direction> {
        self.queue.pop_front()
    }

    pub fn clear(&mut self) {
        self.queue.clear();
    }
}
