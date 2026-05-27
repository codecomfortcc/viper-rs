pub fn pulse_scale(time: f64, speed: f64, min: f32, max: f32) -> f32 {
    let wave = (time * speed).sin() as f32;

    let normalized = (wave + 1.0) * 0.5;

    min + (max - min) * normalized
}
