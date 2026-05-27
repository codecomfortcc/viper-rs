use crate::entities::direction::Direction;
use crate::entities::segment::Segment;
use crate::entities::snake::Snake;
use crate::input::input_buffer::InputBuffer;

pub fn move_snake(snake: &mut Snake, input_buffer: &mut InputBuffer) {
    if let Some(direction) = input_buffer.pop() {
        if direction != snake.direction.opposite() {
            snake.direction = direction;
        }
    }

    let head = snake.head();
    let mut new_head = Segment::new(head.x, head.y);
    match snake.direction {
        Direction::Up => {
            new_head.y -= 1;
        }
        Direction::Down => {
            new_head.y += 1;
        }
        Direction::Left => {
            new_head.x -= 1;
        }
        Direction::Right => {
            new_head.x += 1;
        }
    }
    snake.body.insert(0, new_head);
    snake.body.pop();
}
