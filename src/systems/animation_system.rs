use crate::entities::segment::Segment;
use crate::types::position::Position;

pub fn update_snake_animation(
    prev_body: &Vec<Segment>,
    current_body: &Vec<Segment>,
    render_positions: &mut Vec<Position>,
    move_progress: f32
) {
    render_positions.clear();

    let len = prev_body.len().min(current_body.len());

    for index in 0..len {
        let prev = prev_body[index];
        let current = current_body[index];

        let x = (prev.x as f32) + ((current.x - prev.x) as f32) * move_progress;

        let y = (prev.y as f32) + ((current.y - prev.y) as f32) * move_progress;

        render_positions.push(Position::new(x, y));
    }
}
