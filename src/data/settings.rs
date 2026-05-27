use crate::input::keybinds::Keybinds;

pub struct Settings {
    pub master_volume: f32,
    pub fullscreen: bool,
    pub keybinds: Keybinds,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            master_volume: 1.0,

            fullscreen: false,

            keybinds:
                Keybinds::default(),
        }
    }
}
