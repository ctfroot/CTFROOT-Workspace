use macroquad::prelude::*;

/// Basit voxel karakter: kafa, gövde, 2 kol, 2 bacak.
/// Animasyonsuz, sadece hareket yönüne döner.
pub struct Character {
    pub pos: Vec3,   // ayak pozisyonu
    pub yaw: f32,    // bakış/hareket yönü
}

impl Character {
    pub fn new(spawn: Vec3) -> Self {
        Character {
            pos: spawn,
            yaw: 0.0,
        }
    }

    /// Karakteri çizer (basit kutulardan oluşan insan modeli).
    pub fn draw(&self) {
        let p = self.pos;
        let cy = self.yaw.cos();
        let sy = self.yaw.sin();

        // Yön vektörleri (yaw'a göre)
        let forward = vec3(cy, 0.0, sy);
        let right = vec3(-sy, 0.0, cy);

        // Renkler
        let skin = Color::new(0.95, 0.75, 0.60, 1.0);      // ten rengi
        let shirt = Color::new(0.80, 0.20, 0.20, 1.0);     // kırmızı gömlek
        let pants = Color::new(0.20, 0.30, 0.60, 1.0);     // mavi pantolon
        let hair = Color::new(0.30, 0.20, 0.10, 1.0);      // kahverengi saç

        // BACAKLAR (2 kutu, her biri 0.25x0.7x0.25)
        let leg_h = 0.7;
        let leg_w = 0.25;
        let leg_offset = 0.15; // merkezden sağa/sola kayma

        // Sol bacak
        let left_leg_pos = p + right * (-leg_offset) + vec3(0.0, leg_h / 2.0, 0.0);
        draw_cube(left_leg_pos, Vec3::splat(leg_w).with_y(leg_h), None, pants);

        // Sağ bacak
        let right_leg_pos = p + right * leg_offset + vec3(0.0, leg_h / 2.0, 0.0);
        draw_cube(right_leg_pos, Vec3::splat(leg_w).with_y(leg_h), None, pants);

        // GÖVDE (0.5x0.6x0.3)
        let torso_h = 0.6;
        let torso_pos = p + vec3(0.0, leg_h + torso_h / 2.0, 0.0);
        draw_cube(
            torso_pos,
            vec3(0.5, torso_h, 0.3),
            None,
            shirt,
        );

        // KOLLAR (2 kutu, gövdenin yanlarında)
        let arm_h = 0.55;
        let arm_w = 0.2;
        let arm_offset = 0.35; // gövdeden dışarı kayma

        // Sol kol
        let left_arm_pos = p + right * (-arm_offset) + vec3(0.0, leg_h + torso_h - arm_h / 2.0, 0.0);
        draw_cube(left_arm_pos, Vec3::splat(arm_w).with_y(arm_h), None, shirt);

        // Sağ kol
        let right_arm_pos = p + right * arm_offset + vec3(0.0, leg_h + torso_h - arm_h / 2.0, 0.0);
        draw_cube(right_arm_pos, Vec3::splat(arm_w).with_y(arm_h), None, shirt);

        // KAFA (0.4x0.4x0.4)
        let head_size = 0.4;
        let head_pos = p + vec3(0.0, leg_h + torso_h + head_size / 2.0, 0.0);
        draw_cube(head_pos, Vec3::splat(head_size), None, skin);

        // SAÇ (kafanın üstünde, biraz daha büyük)
        let hair_pos = head_pos + vec3(0.0, head_size * 0.15, 0.0);
        draw_cube(
            hair_pos,
            Vec3::splat(head_size * 1.05),
            None,
            hair,
        );

        // GÖZLER (2 küçük siyah kutu, kafanın önünde)
        let eye_size = 0.08;
        let eye_y = head_pos.y + 0.05;
        let eye_forward = forward * (head_size / 2.0 + 0.01);
        let eye_offset = right * 0.1;

        // Sol göz
        let left_eye = vec3(
            head_pos.x + eye_forward.x + eye_offset.x,
            eye_y,
            head_pos.z + eye_forward.z + eye_offset.z,
        );
        draw_cube(left_eye, Vec3::splat(eye_size), None, BLACK);

        // Sağ göz
        let right_eye = vec3(
            head_pos.x + eye_forward.x - eye_offset.x,
            eye_y,
            head_pos.z + eye_forward.z - eye_offset.z,
        );
        draw_cube(right_eye, Vec3::splat(eye_size), None, BLACK);
    }

    /// Karakteri belirtilen yöne doğru yumuşakça döndürür.
    pub fn rotate_towards(&mut self, target_yaw: f32, speed: f32) {
        let diff = target_yaw - self.yaw;
        // Açı farkını -PI..PI arasına normalize et
        let diff = (diff + std::f32::consts::PI) % (2.0 * std::f32::consts::PI) - std::f32::consts::PI;
        self.yaw += diff * speed;
    }
}
