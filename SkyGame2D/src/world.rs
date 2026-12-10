use macroquad::prelude::*;

const ARKA_PLAN_YOLU: &str = "assets/background.png";
// 0.0 = sabit arka plan, 1.0 = dünya ile aynı hızda
const PARALLAX: f32 = 0.15;

pub struct World {
    pub platforms: Vec<Rect>,
    background: Option<Texture2D>,
}

impl World {
    /// Texture yalnızca burada, bir kez yüklenir.
    pub async fn new() -> Self {
        let background = match load_texture(ARKA_PLAN_YOLU).await {
            Ok(texture) => {
                texture.set_filter(FilterMode::Linear);
                Some(texture)
            }
            Err(err) => {
                // Oyun çökmez, düz gökyüzü rengiyle devam eder.
                error!("Arka plan yuklenemedi ({}): {:?}", ARKA_PLAN_YOLU, err);
                None
            }
        };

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
            background,
        }
    }

    /// Ekran koordinatlarında çizilir: set_default_camera() sonrasında çağırın.
    pub fn draw_background(&self, camera_x: f32) {
        let Some(texture) = &self.background else {
            return;
        };

        let (sw, sh) = (screen_width(), screen_height());
        // En-boy oranını koruyarak ekranı tamamen kapla
        let scale = (sw / texture.width()).max(sh / texture.height());
        let size = vec2(texture.width() * scale, texture.height() * scale);

        // Görsel yatayda kusursuz tekrar eder; en fazla 2 çizim yapılır
        let mut x = -(camera_x * PARALLAX).rem_euclid(size.x);
        let y = sh - size.y;

        while x < sw {
            draw_texture_ex(
                texture,
                x.floor(),
                y,
                WHITE,
                DrawTextureParams {
                    // 1 px bindirme, parçalar arasında çizgi oluşmasını önler
                    dest_size: Some(vec2(size.x + 1.0, size.y)),
                    ..Default::default()
                },
            );
            x += size.x;
        }
    }

    /// Oyun kamerası aktifken çağırın.
    pub fn draw(&self) {
        for platform in &self.platforms {
            draw_rectangle(platform.x, platform.y, platform.w, platform.h, BROWN);
            draw_rectangle(platform.x, platform.y, platform.w, 8.0, GREEN);
        }
    }
}
