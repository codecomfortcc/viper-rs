pub struct Timer {
    pub last_update: f64,
}

impl Timer {
    pub fn new(current_time: f64) -> Self {
        Self {
            last_update: current_time,
        }
    }

    pub fn ready(&mut self, current_time: f64, delay: f64) -> bool {
        if current_time - self.last_update >= delay {
            self.last_update = current_time;

            return true;
        }
        false
    }
}
