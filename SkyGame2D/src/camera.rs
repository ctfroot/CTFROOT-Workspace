
use macroquad::prelude::*;

use crate::player::Player;

pub struct CameraFollow {
    x: f32,
    y: f32,
}

impl CameraFollow {
    pub fn new(player: &Player) -> Self {
        Self {
            x: player.x,
            y: player.y,
        }
    }

    pub fn update(&mut self, player: &Player) {
        let target_x = player.x + player.size / 2.0;
        let target_y = player.y + player.size / 2.0;

        let delta = get_frame_time();
        let smoothness = 1.0 - (-5.0 * delta).exp();

        self.x += (target_x - self.x) * smoothness;
        self.y += (target_y - self.y) * smoothness;
    }

    /// Arka plan parallax'ı için kameranın yumuşatılmış X konumu.
    pub fn x(&self) -> f32 {
        self.x
    }

    pub fn apply(&self) {
        let camera = Camera2D {
            target: vec2(self.x, self.y),

            zoom: vec2(
                2.0 / screen_width(),
                2.0 / screen_height(),
            ),

            ..Default::default()
        };

        set_camera(&camera);
    }
}
