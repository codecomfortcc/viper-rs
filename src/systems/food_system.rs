use crate::core::constants::{ GRID_HEIGHT, GRID_WIDTH };
use crate::entities::food::Food;
use crate::entities::snake::Snake;
use crate::math::random::random_i32;

pub fn spawn_food(snake: &Snake) -> Food {
    let total_cells = (GRID_WIDTH * GRID_HEIGHT) as usize;
    if snake.body.len() >= total_cells {
        return Food::new(0, 0);
    }

    loop {
        let x = random_i32(0, GRID_WIDTH);
        let y = random_i32(0, GRID_HEIGHT);
        let occupied = snake.body.iter().any(|segment| segment.x == x && segment.y == y);

        if !occupied {
            return Food::new(x, y);
        }
    }
}

pub fn check_food_collision(snake: &Snake, food: &Food) -> bool {
    let head = snake.head();
    head.x == food.position.x && head.y == food.position.y
}

pub fn eat_food(snake: &mut Snake) {
    let tail = *snake.body.last().unwrap();
    snake.body.push(tail);
}
