pub fn lerp(current: f32, target: f32, speed: f32) -> f32 {
    current + (target - current) * speed
}

pub fn lerp_f64(current: f64, target: f64, speed: f64) -> f64 {
    current + (target - current) * speed
}
