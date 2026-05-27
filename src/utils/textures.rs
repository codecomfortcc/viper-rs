use macroquad::prelude::*;

pub struct TextureAssets {
    pub head_up: Texture2D,
    pub head_down: Texture2D,
    pub head_left: Texture2D,
    pub head_right: Texture2D,

    pub body_vertical: Texture2D,
    pub body_horizontal: Texture2D,
    pub body_topleft: Texture2D,
    pub body_topright: Texture2D,
    pub body_bottomleft: Texture2D,
    pub body_bottomright: Texture2D,

    pub tail_up: Texture2D,
    pub tail_down: Texture2D,
    pub tail_left: Texture2D,
    pub tail_right: Texture2D,
    pub food: Texture2D,
}

impl TextureAssets {
    pub async fn load() -> Self {
        let head_up = load_texture("assets/textures/snake/head_up.png").await.unwrap();

        let head_down = load_texture("assets/textures/snake/head_down.png").await.unwrap();

        let head_left = load_texture("assets/textures/snake/head_left.png").await.unwrap();

        let head_right = load_texture("assets/textures/snake/head_right.png").await.unwrap();

        let body_vertical = load_texture("assets/textures/snake/body_vertical.png").await.unwrap();

        let body_horizontal = load_texture(
            "assets/textures/snake/body_horizontal.png"
        ).await.unwrap();

        let body_topleft = load_texture("assets/textures/snake/body_topleft.png").await.unwrap();

        let body_topright = load_texture("assets/textures/snake/body_topright.png").await.unwrap();

        let body_bottomleft = load_texture(
            "assets/textures/snake/body_bottomleft.png"
        ).await.unwrap();

        let body_bottomright = load_texture(
            "assets/textures/snake/body_bottomright.png"
        ).await.unwrap();

        let tail_up = load_texture("assets/textures/snake/tail_up.png").await.unwrap();

        let tail_down = load_texture("assets/textures/snake/tail_down.png").await.unwrap();

        let tail_left = load_texture("assets/textures/snake/tail_left.png").await.unwrap();

        let tail_right = load_texture("assets/textures/snake/tail_right.png").await.unwrap();

        let food = load_texture("assets/textures/food/apple.png").await.unwrap();

        let textures = [
            &head_up,
            &head_down,
            &head_left,
            &head_right,

            &body_vertical,
            &body_horizontal,

            &body_topleft,
            &body_topright,

            &body_bottomleft,
            &body_bottomright,

            &tail_up,
            &tail_down,
            &tail_left,
            &tail_right,

            &food,
        ];

        for texture in textures {
            texture.set_filter(FilterMode::Nearest);
        }

        Self {
            head_up,
            head_down,
            head_left,
            head_right,

            body_vertical,
            body_horizontal,

            body_topleft,
            body_topright,

            body_bottomleft,
            body_bottomright,

            tail_up,
            tail_down,
            tail_left,
            tail_right,

            food,
        }
    }
}
