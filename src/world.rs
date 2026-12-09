
use macroquad::prelude::*;

pub struct World {
    pub platforms: Vec<Rect>,
}

impl World {
    pub fn new() -> Self {
        Self {
            platforms: vec![
                Rect::new(-1000.0, 520.0, 10000.0, 500.0),
                Rect::new(350.0, 450.0, 130.0, 25.0),
                Rect::new(570.0, 390.0, 130.0, 25.0),
                Rect::new(820.0, 330.0, 150.0, 25.0),
                Rect::new(1100.0, 440.0, 180.0, 25.0),
                Rect::new(1450.0, 380.0, 150.0, 25.0),
                Rect::new(1750.0, 320.0, 150.0, 25.0),
            ],
        }
    }

    pub fn draw(&self) {
        // Bulutlar
        for x in [
            -500.0, 0.0, 500.0, 1000.0,
            1500.0, 2000.0, 2500.0,
        ] {
            draw_circle(x, 130.0, 30.0, WHITE);
            draw_circle(x + 35.0, 115.0, 40.0, WHITE);
            draw_circle(x + 75.0, 135.0, 28.0, WHITE);
        }

        // Uzak tepeler
        draw_circle(-100.0, 540.0, 180.0, DARKGREEN);
        draw_circle(450.0, 550.0, 220.0, DARKGREEN);
        draw_circle(1100.0, 550.0, 200.0, DARKGREEN);
        draw_circle(1900.0, 550.0, 240.0, DARKGREEN);

        // Platformlar
        for platform in self.platforms.iter() {
            draw_rectangle(
                platform.x,
                platform.y,
                platform.w,
                platform.h,
                BROWN,
            );

            draw_rectangle(
                platform.x,
                platform.y,
                platform.w,
                8.0,
                GREEN,
            );
        }
    }
}
