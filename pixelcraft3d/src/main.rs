use macroquad::prelude::*;

mod block;
mod character;
mod player;
mod raycast;
mod world;

use block::BlockType;
use character::Character;
use player::Player;
use world::World;

const REACH: f32 = 8.0;
const THIRD_PERSON_DIST: f32 = 4.5; // kamera geriye ne kadar çekilsin

fn window_conf() -> Conf {
    Conf {
        window_title: "PixelCraft 3D".to_owned(),
        window_width: 960,
        window_height: 540,
        ..Default::default()
    }
}

fn draw_block_outline(center: Vec3, half: f32, color: Color) {
    let corners = [
        vec3(center.x - half, center.y - half, center.z - half),
        vec3(center.x + half, center.y - half, center.z - half),
        vec3(center.x + half, center.y - half, center.z + half),
        vec3(center.x - half, center.y - half, center.z + half),
        vec3(center.x - half, center.y + half, center.z - half),
        vec3(center.x + half, center.y + half, center.z - half),
        vec3(center.x + half, center.y + half, center.z + half),
        vec3(center.x - half, center.y + half, center.z + half),
    ];
    let edges = [
        (0, 1), (1, 2), (2, 3), (3, 0),
        (4, 5), (5, 6), (6, 7), (7, 4),
        (0, 4), (1, 5), (2, 6), (3, 7),
    ];
    for (a, b) in edges {
        draw_line_3d(corners[a], corners[b], color);
    }
}

fn draw_hotbar(selected: BlockType) {
    let slot = 60.0;
    let gap = 10.0;
    let total = slot * 2.0 + gap;
    let start_x = (screen_width() - total) / 2.0;
    let y = screen_height() - slot - 20.0;

    let items = [
        (BlockType::Green, "1"),
        (BlockType::Blue, "2"),
    ];

    for (i, (block, key)) in items.iter().enumerate() {
        let x = start_x + i as f32 * (slot + gap);
        let is_sel = *block == selected;

        draw_rectangle(x, y, slot, slot, Color::new(0.0, 0.0, 0.0, 0.45));
        let border = if is_sel { WHITE } else { Color::new(1.0, 1.0, 1.0, 0.25) };
        let bw = if is_sel { 3.0 } else { 1.0 };
        draw_rectangle(x, y, slot, bw, border);
        draw_rectangle(x, y + slot - bw, slot, bw, border);
        draw_rectangle(x, y, bw, slot, border);
        draw_rectangle(x + slot - bw, y, bw, slot, border);

        draw_rectangle(x + 12.0, y + 12.0, slot - 24.0, slot - 24.0, block.color());
        draw_text(key, x + 5.0, y + 16.0, 22.0, WHITE);
    }
}

fn draw_crosshair() {
    let cx = screen_width() / 2.0;
    let cy = screen_height() / 2.0;
    let len = 8.0;
    let c = Color::new(1.0, 1.0, 1.0, 0.8);
    draw_line(cx - len, cy, cx + len, cy, 2.0, c);
    draw_line(cx, cy - len, cx, cy + len, 2.0, c);
}

#[macroquad::main(window_conf)]
async fn main() {
    let _ = set_cursor_grab(true);
    show_mouse(false);

    let mut world = World::generate_island();
    let spawn = world.spawn_point();
    let mut player = Player::new(spawn);
    let mut character = Character::new(spawn);
    let mut selected = BlockType::Green;
    let mut prev_mouse = mouse_position();
    let mut first_person = true; // V ile değişir

    loop {
        let dt = get_frame_time().min(0.05);

        // Fare ile bakış
        let (mx, my) = mouse_position();
        let dx = mx - prev_mouse.0;
        let dy = my - prev_mouse.1;
        prev_mouse = (mx, my);
        player.look(dx, dy);

        // FOV ayarı
        player.update_fov();

        // Görüş modu değiştirme
        if is_key_pressed(KeyCode::V) {
            first_person = !first_person;
        }

        // Blok seçimi
        if is_key_pressed(KeyCode::Key1) {
            selected = BlockType::Green;
        }
        if is_key_pressed(KeyCode::Key2) {
            selected = BlockType::Blue;
        }

        // Hareket / fizik
        player.update(dt, &world);

        // Karakteri oyuncu pozisyonuna götür ve döndür
        character.pos = player.pos;
        let move_dir = vec3(player.vel.x, 0.0, player.vel.z);
        if move_dir.length_squared() > 0.1 {
            let target_yaw = move_dir.y.atan2(move_dir.x);
            character.rotate_towards(target_yaw, 10.0 * dt);
        } else {
            character.rotate_towards(player.yaw, 5.0 * dt);
        }

        // Raycast (her zaman gözden — hedefleme tutarlı kalsın)
        let eye = player.eye_pos();
        let dir = player.look_dir();
        let hit = raycast::raycast(eye, dir, REACH, |x, y, z| world.is_solid(x, y, z));

        // Sol tık: kır
        if is_mouse_button_pressed(MouseButton::Left) {
            if let Some(h) = hit {
                world.set_block(h.block.0, h.block.1, h.block.2, None);
            }
        }

        // Sağ tık: yerleştir
        if is_mouse_button_pressed(MouseButton::Right) {
            if let Some(h) = hit {
                let px = h.block.0 + h.normal.x as i32;
                let py = h.block.1 + h.normal.y as i32;
                let pz = h.block.2 + h.normal.z as i32;
                if h.normal != Vec3::ZERO && !player.intersects_block(px, py, pz) {
                    world.set_block(px, py, pz, Some(selected));
                }
            }
        }

        // ================= KAMERA POZİSYONU =================
        let cam_pos = if first_person {
            eye
        } else {
            // Üçüncü şahıs: kamerayı geriye çek, duvara girmesin diye
            // oyuncunun arkasına doğru raycast at.
            let back_hit = raycast::raycast(
                eye,
                -dir, // geriye doğru
                THIRD_PERSON_DIST,
                |x, y, z| world.is_solid(x, y, z),
            );
            let dist = match back_hit {
                Some(h) if h.distance > 0.2 => h.distance - 0.2,
                Some(_) => 0.4,
                None => THIRD_PERSON_DIST,
            };
            eye - dir * dist + vec3(0.0, 0.25, 0.0)
        };

        // ================= RENDER =================
        clear_background(Color::new(0.45, 0.72, 0.95, 1.0));

        set_camera(&Camera3D {
            position: cam_pos,
            target: eye + dir,
            up: vec3(0.0, 1.0, 0.0),
            fovy: player.fov,
            ..Default::default()
        });

        world.draw();

        // Karakter yalnızca üçüncü şahısta çizilir
        // (birinci şahısta kamera kafasının içinde olduğu için)
        if !first_person {
            character.draw();
        }

        if let Some(h) = hit {
            let c = vec3(
                h.block.0 as f32 + 0.5,
                h.block.1 as f32 + 0.5,
                h.block.2 as f32 + 0.5,
            );
            draw_block_outline(c, 0.505, BLACK);
        }

        set_default_camera();

        // ================= HUD =================
        draw_crosshair();
        draw_hotbar(selected);

        draw_text(
            &format!("SECILI BLOK: {}", selected.name()),
            10.0,
            30.0,
            30.0,
            WHITE,
        );
        draw_text(&format!("FOV: {:.0}", player.fov), 10.0, 60.0, 24.0, WHITE);
        draw_text(
            if first_person { "MOD: Birinci Sahis (V: Degistir)" } else { "MOD: Ucuncu Sahis (V: Degistir)" },
            10.0,
            88.0,
            24.0,
            YELLOW,
        );
        draw_text(
            "WASD: Hareket  SPACE: Zipla  SOL TIK: Kir  SAG TIK: Koy  1/2: Blok  Tekerlek: FOV  V: Kamera",
            10.0,
            screen_height() - 12.0,
            22.0,
            WHITE,
        );

        next_frame().await
    }
}
