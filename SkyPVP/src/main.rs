use macroquad::prelude::*;

mod block;
mod character;
mod player;
mod raycast;
mod sky;
mod touch;
mod world;

use character::Character;
use player::Player;
use world::World;

fn window_conf() -> Conf {
    Conf { window_title: "SkyPVP".to_owned(), fullscreen: true, ..Default::default() }
}

fn texture(bytes: &[u8]) -> Texture2D {
    let t = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
    t.set_filter(FilterMode::Nearest);
    t
}

#[macroquad::main(window_conf)]
async fn main() {
    simulate_mouse_with_touch(false);
    let textures = [
        texture(include_bytes!("../assets/grass.png")),
        texture(include_bytes!("../assets/dirt.png")),
        texture(include_bytes!("../assets/stone.png")),
    ];
    let world = World::generate(&textures);
    let spawn = world.spawn_point();
    let mut player = Player::new(spawn);
    let mut character = Character::new(spawn);
    let mut sky = sky::Sky::new();
    let mut sky_pos = Vec3::ZERO;
    let mut controls = touch::Controls::default();
    let (mut first_person, mut paused, mut blend) = (true, false, 0.0f32);

    loop {
        let dt = get_frame_time().min(0.05);
        let input = controls.read(paused);
        if input.pause { paused = true; }
        if input.resume { paused = false; }
        if !paused {
            if input.camera { first_person = !first_person; }
            player.look(input.look.x, input.look.y);
            player.update(dt, &world, input.forward, input.jump);
            character.pos = player.pos;
            character.rotate_towards(player.yaw, 10.0 * dt);
            let target = if first_person { 0.0 } else { 1.0 };
            blend += (target - blend) * (10.0 * dt).min(1.0);
        }

        let eye = player.eye_pos();
        let dir = player.look_dir();
        let max = match raycast::raycast(eye, -dir, 4.5, |x, y, z| world.is_solid(x, y, z)) {
            Some(h) => (h.distance - 0.2).max(0.0),
            None => 4.5,
        };
        let cam = eye - dir * (max * blend) + vec3(0.0, 0.25 * blend, 0.0);

        clear_background(BLACK);
        set_camera(&Camera3D {
            position: cam,
            target: cam + dir,
            up: Vec3::Y,
            fovy: 70f32.to_radians(),
            ..Default::default()
        });
        sky.draw(cam, &mut sky_pos);
        world.draw(cam, dir);
        if blend > 0.3 { character.draw(); }

        set_default_camera();
        touch::draw_hud(&input, paused);
        next_frame().await
    }
}
