use macroquad::rand::gen_range;

pub fn random_i32(min: i32, max: i32) -> i32 {
    gen_range(min, max)
}

pub fn random_f32(min: f32, max: f32) -> f32 {
    gen_range(min, max)
}
