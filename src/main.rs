#![allow(dead_code)]
#![allow(unused_imports)]

use macroquad::prelude::*;

mod animation;
mod core;
mod data;
mod entities;
mod input;
mod math;
mod rendering;
mod systems;
mod types;
mod ui;
mod utils;

use core::game::Game;
use core::game_state::GameState;
use core::window::window_conf;

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new().await;

    loop {
        let dt = get_frame_time();
        if dt > 0.25 && game.game_state == GameState::Playing {
            game.game_state = GameState::Paused;
            game.last_update = get_time();
        }

        game.update();
        game.render();
        next_frame().await;
    }
}
