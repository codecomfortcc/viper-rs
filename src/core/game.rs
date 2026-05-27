use macroquad::prelude::*;

use crate::animation::pulse::pulse_scale;
use crate::core::constants::{ FOOD_PULSE_MAX, FOOD_PULSE_MIN, FOOD_PULSE_SPEED };
use crate::systems::animation_system::update_snake_animation;
use crate::core::difficulty::get_move_delay;
use crate::core::game_state::GameState;
use crate::data::score::Score;
use crate::data::statistics::Statistics;
use crate::entities::food::Food;
use crate::entities::segment::Segment;
use crate::entities::snake::Snake;
use crate::input::input_buffer::InputBuffer;
use crate::rendering::board_renderer::draw_board;
use crate::rendering::food_renderer::draw_food;
use crate::rendering::snake_renderer::draw_snake;
use crate::rendering::theme::BACKGROUND_COLOR;
use crate::systems::camera_system::CameraSystem;
use crate::systems::collision_system::{ check_self_collision, check_wall_collision };
use crate::systems::food_system::{ check_food_collision, eat_food, spawn_food };
use crate::systems::input_system::handle_input;
use crate::systems::movement_system::move_snake;
use crate::types::position::Position;
use crate::ui::game_over::draw_game_over;
use crate::ui::hud::draw_hud;
use crate::ui::pause::draw_pause_overlay;
use crate::utils::textures::TextureAssets;

pub struct Game {
    pub snake: Snake,
    pub food: Food,
    pub score: Score,
    pub statistics: Statistics,
    pub input_buffer: InputBuffer,
    pub game_state: GameState,
    pub last_update: f64,
    pub move_progress: f32,
    pub snake_render_positions: Vec<Position>,
    pub snake_prev_body: Vec<Segment>,
    pub camera: CameraSystem,
    pub textures: TextureAssets,
}

impl Game {
    pub async fn new() -> Self {
        let snake = Snake::new();
        let food = spawn_food(&snake);
        let positions: Vec<Position> = snake.body
            .iter()
            .map(|s| Position::new(s.x as f32, s.y as f32))
            .collect();
        let prev_body = snake.body.clone();

        Self {
            food,
            score: Score::new(),
            statistics: Statistics::new(),
            input_buffer: InputBuffer::new(),
            game_state: GameState::Playing,
            last_update: get_time(),
            move_progress: 1.0,
            snake_render_positions: positions,
            snake_prev_body: prev_body,
            camera: CameraSystem::new(),
            textures: TextureAssets::load().await,
            snake,
        }
    }

    pub fn update(&mut self) {
        match self.game_state {
            GameState::Playing => {
                self.update_playing();
            }
            GameState::Paused => {
                self.update_paused();
            }
            GameState::GameOver => {
                self.update_game_over();
            }
            GameState::Menu => {}
        }
        self.update_animations();
        self.camera.update();
    }

    fn update_playing(&mut self) {
        handle_input(&self.snake, &mut self.input_buffer);

        if is_key_pressed(KeyCode::Escape) {
            self.game_state = GameState::Paused;
            return;
        }

        let move_delay = get_move_delay(self.snake.len());
        let elapsed = get_time() - self.last_update;

        self.move_progress = (elapsed / move_delay).min(1.0) as f32;

        if elapsed < move_delay {
            return;
        }

        self.last_update = get_time();
        self.move_progress = 0.0;
        self.snake_prev_body = self.snake.body.clone();
        move_snake(&mut self.snake, &mut self.input_buffer);
        self.snake_prev_body = self.snake.body.clone();
        if check_wall_collision(&self.snake) || check_self_collision(&self.snake) {
            self.statistics.add_death();
            self.camera.shake(8.0);
            self.game_state = GameState::GameOver;
            return;
        }

        if check_food_collision(&self.snake, &self.food) {
            eat_food(&mut self.snake);
            self.food = spawn_food(&self.snake);
            self.score.increase();
            self.statistics.add_food();
            self.statistics.update_longest(self.snake.len());
            self.camera.shake(2.0);
        }
    }

    fn update_paused(&mut self) {
        if is_key_pressed(KeyCode::Escape) {
            self.game_state = GameState::Playing;
            self.last_update = get_time();
        }
    }

    fn update_game_over(&mut self) {
        if is_key_pressed(KeyCode::R) {
            self.restart();
        }
    }

    fn update_animations(&mut self) {
        update_snake_animation(
            &self.snake_prev_body,
            &self.snake.body,
            &mut self.snake_render_positions,
            self.move_progress
        );
        self.food.scale = pulse_scale(get_time(), FOOD_PULSE_SPEED, FOOD_PULSE_MIN, FOOD_PULSE_MAX);
    }

    pub fn render(&self) {
        clear_background(BACKGROUND_COLOR);
        set_default_camera();

        let (shake_x, shake_y) = self.camera.offset();
        let (board_x, board_y) = draw_board(shake_x, shake_y);

        draw_food(&self.food, &self.textures.food, board_x, board_y);
        draw_snake(
            &self.snake,
            &self.snake_render_positions,
            &self.snake_prev_body,
            self.move_progress,
            &self.textures,
            board_x,
            board_y
        );

        self.draw_ui();
    }

    fn draw_ui(&self) {
        draw_hud(&self.score);

        match self.game_state {
            GameState::Paused => {
                draw_pause_overlay();
            }
            GameState::GameOver => {
                draw_game_over();
            }
            _ => {}
        }
    }

    pub fn restart(&mut self) {
        self.snake = Snake::new();
        self.food = spawn_food(&self.snake);
        self.score.reset();
        self.input_buffer.clear();
        self.game_state = GameState::Playing;
        self.last_update = get_time();
        self.move_progress = 1.0;
        let positions: Vec<Position> = self.snake.body
            .iter()
            .map(|s| Position::new(s.x as f32, s.y as f32))
            .collect();
        self.snake_prev_body = self.snake.body.clone();
        self.snake_render_positions = positions;
        self.camera = CameraSystem::new();
    }
}
