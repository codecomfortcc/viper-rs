use crate::entities::snake::Snake;
use crate::types::position::Position;

pub fn update_snake_animation(
    snake:&Snake,
    prev_positions:&Vec<Position>,
    render_positions:&mut Vec<Position>,
    move_progress:f32,
){
    render_positions.clear();

    for(index,segment)in snake.body.iter().enumerate(){
        let current_x=segment.x as f32;
        let current_y=segment.y as f32;

        let previous=
            if index<prev_positions.len(){
                prev_positions[index]
            }else{
                Position::new(current_x,current_y)
            };

        let interpolated_x=
            previous.x+
            (current_x-previous.x)*move_progress;

        let interpolated_y=
            previous.y+
            (current_y-previous.y)*move_progress;

        render_positions.push(
            Position::new(
                interpolated_x,
                interpolated_y,
            ),
        );
    }
}
