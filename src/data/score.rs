pub struct Score {
    pub current: usize,
    pub high_score: usize,
}

impl Score {
    pub fn new() -> Self {
        Self {
            current: 0,

            high_score: 0,
        }
    }


    pub fn increase(&mut self) {
        self.current += 1;

        if self.current > self.high_score {
            self.high_score = self.current;
        }
    }


    pub fn reset(&mut self) {
        self.current = 0;
    }
}
