
use macroquad::prelude::*;

use crate::player::Player;

pub struct Animator {
    frame: usize,
    timer: f32,

    frame_width: f32,
    frame_height: f32,

    row: usize,
}

impl Animator {
    pub fn new(texture: &Texture2D) -> Self {
        Self {
            frame: 0,
            timer: 0.0,

            frame_width: texture.width() / 6.0,
            frame_height: texture.height() / 5.0,

            row: 0,
        }
    }

    pub fn update(&mut self, delta: f32, player: &Player) {
        let jumping = !player.on_ground;

        let frame_duration;

        // Hangi animasyon satırı kullanılacak?
        if player.attack_timer > 0.0 {
            self.row = 4;
            frame_duration = 0.08;
        } else if jumping {
            self.row = 3;
            frame_duration = 0.15;
        } else if player.moving && player.running_mode {
            self.row = 2;
            frame_duration = 0.10;
        } else if player.moving {
            self.row = 1;
            frame_duration = 0.12;
        } else {
            self.row = 0;
            frame_duration = 0.25;
        }

        // Animasyon zamanlayıcısı
        self.timer += delta;

        if self.timer >= frame_duration {
            self.frame = (self.frame + 1) % 6;
            self.timer = 0.0;
        }

        // Saldırı bitince ilk kareye dön
        if player.attack_timer <= 0.0 && self.row == 4 {
            self.frame = 0;
        }
    }

    pub fn draw(&self, texture: &Texture2D, player: &Player) {
        let source_x = self.frame as f32 * self.frame_width;
        let source_y = self.row as f32 * self.frame_height;

        draw_texture_ex(
            texture,
            player.x - 30.0,
            player.y - 40.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(100.0, 80.0)),

                source: Some(Rect::new(
                    source_x,
                    source_y,
                    self.frame_width,
                    self.frame_height,
                )),

                flip_x: player.facing < 0.0,

                ..Default::default()
            },
        );
    }
}
