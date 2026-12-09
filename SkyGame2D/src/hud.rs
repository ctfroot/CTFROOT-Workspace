
use macroquad::prelude::*;

use crate::player::Player;

pub struct Hud {
    displayed_fps: f32,
    fps_timer: f32,
    frame_count: u32,
}

impl Hud {
    pub fn new() -> Self {
        Self {
            displayed_fps: 0.0,
            fps_timer: 0.0,
            frame_count: 0,
        }
    }

    pub fn update(&mut self, delta: f32) {
        self.fps_timer += delta;
        self.frame_count += 1;

        if self.fps_timer >= 0.5 {
            self.displayed_fps =
                self.frame_count as f32 / self.fps_timer;

            self.frame_count = 0;
            self.fps_timer = 0.0;
        }
    }

    pub fn draw(&self, player: &Player) {
        let fps_text = format!("FPS: {:.0}", self.displayed_fps);

        draw_text(
            &fps_text,
            20.0,
            30.0,
            25.0,
            WHITE,
        );

        draw_text(
            "Sol/Sag Fare: Hareket | M: Zipla | R: Saldir | H: Kosma",
            20.0,
            60.0,
            18.0,
            WHITE,
        );

        let run_text = if player.running_mode {
            "KOSMA: ACIK"
        } else {
            "KOSMA: KAPALI"
        };

        draw_text(
            run_text,
            20.0,
            85.0,
            18.0,
            WHITE,
        );
    }
}
