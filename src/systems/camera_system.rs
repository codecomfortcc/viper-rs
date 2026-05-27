use crate::animation::shake::random_shake;

pub struct CameraSystem {
    pub shake_intensity: f32,
    pub shake_decay: f32,
}

impl CameraSystem {
    pub fn new() -> Self {
        Self {
            shake_intensity: 0.0,
            shake_decay: 0.88,
        }
    }

    pub fn update(&mut self) {
        self.shake_intensity *= self.shake_decay;
        if self.shake_intensity < 0.01 {
            self.shake_intensity = 0.0;
        }
    }

    pub fn shake(&mut self, intensity: f32) {
        self.shake_intensity = intensity;
    }

    pub fn offset(&self) -> (f32, f32) {
        if self.shake_intensity <= 0.0 {
            return (0.0, 0.0);
        }
        random_shake(self.shake_intensity)
    }
}
