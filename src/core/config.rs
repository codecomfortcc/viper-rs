pub struct Config {
    pub fullscreen: bool,
    pub vsync: bool,
    pub debug: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            fullscreen: false,
            vsync: true,
            debug: false,
        }
    }
}
