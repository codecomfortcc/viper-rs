use macroquad::rand::gen_range;

pub fn random_shake(intensity: f32) -> (f32, f32) {
    (gen_range(-intensity, intensity), gen_range(-intensity, intensity))
}
