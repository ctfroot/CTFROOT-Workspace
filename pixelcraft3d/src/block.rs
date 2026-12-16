use macroquad::prelude::Color;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BlockType {
    Green,
    Blue,
}

impl BlockType {
    pub fn color(self) -> Color {
        match self {
            BlockType::Green => Color::new(0.24, 0.62, 0.22, 1.0),
            BlockType::Blue => Color::new(0.22, 0.42, 0.82, 1.0),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            BlockType::Green => "YESIL",
            BlockType::Blue => "MAVI",
        }
    }
}
