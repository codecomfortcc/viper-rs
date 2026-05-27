use crate::core::constants::{ GRID_HEIGHT, GRID_WIDTH };

use crate::entities::snake::Snake;

pub fn check_wall_collision(snake: &Snake) -> bool {
    let head = snake.head();

    head.x < 0 || head.y < 0 || head.x >= GRID_WIDTH || head.y >= GRID_HEIGHT
}

pub fn check_self_collision(snake: &Snake) -> bool {
    let head = snake.head();

    snake.body
        .iter()
        .skip(1)
        .any(|segment| { segment.x == head.x && segment.y == head.y })
}
