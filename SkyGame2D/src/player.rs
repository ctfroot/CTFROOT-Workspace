
use macroquad::prelude::*;

pub struct Player {
    pub x: f32,
    pub y: f32,

    pub size: f32,
    pub velocity_y: f32,

    pub on_ground: bool,
    pub facing: f32,

    pub running_mode: bool,
    pub moving: bool,

    pub attack_timer: f32,
}

impl Player {
    pub fn new() -> Self {
        Self {
            x: 200.0,
            y: 300.0,

            size: 40.0,
            velocity_y: 0.0,

            on_ground: false,
            facing: 1.0,

            running_mode: false,
            moving: false,

            attack_timer: 0.0,
        }
    }

    pub fn handle_input(&mut self, delta: f32) {
        let speed = 180.0;
        let run_speed = 300.0;

        // H ile koşma modunu aç/kapat
        if is_key_pressed(KeyCode::H) {
            self.running_mode = !self.running_mode;
        }

        let current_speed = if self.running_mode {
            run_speed
        } else {
            speed
        };

        // Yatay hareket
        let mut direction = 0.0;

        if is_mouse_button_down(MouseButton::Left) {
            direction -= 1.0;
        }

        if is_mouse_button_down(MouseButton::Right) {
            direction += 1.0;
        }

        self.moving = direction != 0.0;

        if direction != 0.0 {
            self.facing = direction;
        }

        self.x += direction * current_speed * delta;

        // Saldırı: R
        if is_key_pressed(KeyCode::R) && self.attack_timer <= 0.0 {
            self.attack_timer = 0.65;
        }

        if self.attack_timer > 0.0 {
            self.attack_timer -= delta;
        }

        // Zıplama: M
        if is_key_pressed(KeyCode::M) && self.on_ground {
            self.velocity_y = -450.0;
            self.on_ground = false;
        }
    }

    pub fn update_physics(
        &mut self,
        delta: f32,
        platforms: &[Rect],
    ) {
        let gravity = 900.0;

        let previous_bottom = self.y + self.size;

        // Yer çekimi
        self.velocity_y += gravity * delta;

        // Dikey hareket
        self.y += self.velocity_y * delta;

        self.on_ground = false;

        // Platform çarpışmaları
        if self.velocity_y >= 0.0 {
            for platform in platforms.iter() {
                let player_bottom = self.y + self.size;

                let horizontal_overlap =
                    self.x + self.size > platform.x
                    && self.x < platform.x + platform.w;

                let crossed_platform =
                    previous_bottom <= platform.y
                    && player_bottom >= platform.y;

                if horizontal_overlap && crossed_platform {
                    self.y = platform.y - self.size;
                    self.velocity_y = 0.0;
                    self.on_ground = true;
                }
            }
        }
    }
}
