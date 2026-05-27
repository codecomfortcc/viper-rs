use crate::types::rect::Rect;

pub struct Button {
    pub rect: Rect,

    pub text: String,
}

impl Button {
    pub fn new(rect: Rect, text: &str) -> Self {
        Self {
            rect,

            text: text.to_string(),
        }
    }
}
