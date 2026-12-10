mod player;
mod animation;
mod camera;
mod world;
mod hud;

use macroquad::prelude::*;

use player::Player;
use animation::Animator;
use camera::CameraFollow;
use world::World;
use hud::Hud;

#[macroquad::main("SkyGame 2D")]
async fn main() {
    // Sistemleri oluştur
    let knight_texture = load_texture("assets/knight_sheet.png")
        .await
        .expect("assets/knight_sheet.png yuklenemedi");

    knight_texture.set_filter(FilterMode::Nearest);

    let mut player = Player::new();
    let mut animator = Animator::new(&knight_texture);
    let mut camera = CameraFollow::new(&player);
    let world = World::new().await;
    let mut hud = Hud::new();

    loop {
        let delta = get_frame_time();

        // Oyuncu kontrolleri
        player.handle_input(delta);

        // Fizik ve platform çarpışmaları
        player.update_physics(delta, &world.platforms);

        // Animasyon
        animator.update(delta, &player);

        // Kamera
        camera.update(&player);

        // FPS
        hud.update(delta);

        // Ekranı temizle (görsel yüklenemezse bu renk görünür)
        clear_background(Color::from_rgba(105, 180, 235, 255));

        // Arka plan: ekran koordinatlarında, her şeyin arkasında
        set_default_camera();
        world.draw_background(camera.x());

        // Oyun kamerası
        camera.apply();

        // Dünya
        world.draw();

        // Oyuncu
        animator.draw(&knight_texture, &player);

        // Arayüz
        set_default_camera();
        hud.draw(&player);

        next_frame().await;
    }
}
