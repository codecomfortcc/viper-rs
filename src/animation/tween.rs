pub struct Tween {
    pub current: f32,

    pub target: f32,

    pub speed: f32,
}

impl Tween {
    pub fn new(value: f32, speed: f32) -> Self {
        Self {
            current: value,

            target: value,

            speed,
        }
    }

    pub fn update(&mut self) {
        self.current += (self.target - self.current) * self.speed;
    }

    pub fn set_target(&mut self, target: f32) {
        self.target = target;
    }
}
