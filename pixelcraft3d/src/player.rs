use macroquad::prelude::*;

use crate::world::World;

const HALF_WIDTH: f32 = 0.3;
const HEIGHT: f32 = 1.8;
const EYE_HEIGHT: f32 = 1.62;
const WALK_SPEED: f32 = 5.5;
const GRAVITY: f32 = 26.0;
const JUMP_SPEED: f32 = 9.0;
const EPS: f32 = 0.001;

pub struct Player {
    pub pos: Vec3,
    pub vel: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub on_ground: bool,
    pub fov: f32, // GÖRÜŞ AÇISI (derece)
}

impl Player {
    pub fn new(spawn: Vec3) -> Self {
        Player {
            pos: spawn,
            vel: Vec3::ZERO,
            yaw: -std::f32::consts::FRAC_PI_2,
            pitch: -0.15,
            on_ground: false,
            fov: 70.0, // varsayılan FOV
        }
    }

    pub fn look(&mut self, dx: f32, dy: f32) {
        const SENS: f32 = 0.0032;
        self.yaw += dx * SENS;
        self.pitch -= dy * SENS;
        let limit = std::f32::consts::FRAC_PI_2 - 0.05;
        self.pitch = self.pitch.clamp(-limit, limit);
    }

    /// Fare tekerleği ile FOV ayarı (30-110 derece arası)
    pub fn update_fov(&mut self) {
        let (_, wheel_y) = mouse_wheel();
        if wheel_y != 0.0 {
            self.fov -= wheel_y * 5.0;
            self.fov = self.fov.clamp(30.0, 110.0);
        }
    }

    pub fn look_dir(&self) -> Vec3 {
        let cp = self.pitch.cos();
        vec3(cp * self.yaw.cos(), self.pitch.sin(), cp * self.yaw.sin())
    }

    pub fn eye_pos(&self) -> Vec3 {
        self.pos + Vec3::new(0.0, EYE_HEIGHT, 0.0)
    }

    pub fn intersects_block(&self, x: i32, y: i32, z: i32) -> bool {
        let minx = self.pos.x - HALF_WIDTH;
        let maxx = self.pos.x + HALF_WIDTH;
        let miny = self.pos.y;
        let maxy = self.pos.y + HEIGHT;
        let minz = self.pos.z - HALF_WIDTH;
        let maxz = self.pos.z + HALF_WIDTH;

        (x as f32) < maxx
            && (x as f32 + 1.0) > minx
            && (y as f32) < maxy
            && (y as f32 + 1.0) > miny
            && (z as f32) < maxz
            && (z as f32 + 1.0) > minz
    }

    pub fn update(&mut self, dt: f32, world: &World) {
        let fwd = vec3(self.yaw.cos(), 0.0, self.yaw.sin());
        let right = vec3(-self.yaw.sin(), 0.0, self.yaw.cos());

        let mut wish = Vec3::ZERO;
        if is_key_down(KeyCode::W) { wish += fwd; }
        if is_key_down(KeyCode::S) { wish -= fwd; }
        if is_key_down(KeyCode::D) { wish += right; }
        if is_key_down(KeyCode::A) { wish -= right; }
        if wish.length_squared() > 0.0 {
            wish = wish.normalize();
        }
        self.vel.x = wish.x * WALK_SPEED;
        self.vel.z = wish.z * WALK_SPEED;

        if is_key_down(KeyCode::Space) && self.on_ground {
            self.vel.y = JUMP_SPEED;
            self.on_ground = false;
        }
        self.vel.y -= GRAVITY * dt;
        if self.vel.y < -40.0 {
            self.vel.y = -40.0;
        }

        let (p, _) = axis_move(world, self.pos, self.vel.x * dt, 0);
        self.pos = p;
        let (p, _) = axis_move(world, self.pos, self.vel.z * dt, 2);
        self.pos = p;
        let (p, hit_ground) = axis_move(world, self.pos, self.vel.y * dt, 1);
        self.pos = p;
        self.on_ground = hit_ground && self.vel.y <= 0.0;
        if self.on_ground {
            self.vel.y = 0.0;
        }

        if self.pos.y < -30.0 {
            self.pos = world.spawn_point();
            self.vel = Vec3::ZERO;
        }
    }
}

fn axis_move(world: &World, pos: Vec3, delta: f32, axis: usize) -> (Vec3, bool) {
    if delta == 0.0 {
        return (pos, false);
    }

    let mut p = pos;
    p[axis] += delta;

    let minx = (p.x - HALF_WIDTH).floor() as i32;
    let maxx = (p.x + HALF_WIDTH).floor() as i32;
    let miny = p.y.floor() as i32;
    let maxy = (p.y + HEIGHT).floor() as i32;
    let minz = (p.z - HALF_WIDTH).floor() as i32;
    let maxz = (p.z + HALF_WIDTH).floor() as i32;

    for bx in minx..=maxx {
        for by in miny..=maxy {
            for bz in minz..=maxz {
                if world.is_solid(bx, by, bz) {
                    match axis {
                        0 => {
                            if delta > 0.0 {
                                p.x = bx as f32 - HALF_WIDTH - EPS;
                            } else {
                                p.x = bx as f32 + 1.0 + HALF_WIDTH + EPS;
                            }
                        }
                        1 => {
                            if delta > 0.0 {
                                p.y = by as f32 - HEIGHT - EPS;
                            } else {
                                p.y = by as f32 + 1.0 + EPS;
                            }
                        }
                        _ => {
                            if delta > 0.0 {
                                p.z = bz as f32 - HALF_WIDTH - EPS;
                            } else {
                                p.z = bz as f32 + 1.0 + HALF_WIDTH + EPS;
                            }
                        }
                    }
                    return (p, true);
                }
            }
        }
    }

    (p, false)
}
