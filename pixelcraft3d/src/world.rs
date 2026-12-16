use std::collections::HashMap;

use macroquad::prelude::*;

use crate::block::BlockType;

/// Voxel dünyası. HashMap ile yalnızca dolu bloklar saklanır
/// (bellek israfı yok, boş hücreler için yer ayrılmaz).
pub struct World {
    blocks: HashMap<(i32, i32, i32), BlockType>,
}

/// Deterministik hafif hash: harici `rand` bağımlılığı olmadan
/// ada şekli ve blok renklerini "rastgele" yapar.
fn hash3(x: i32, y: i32, z: i32) -> u32 {
    let mut h = (x as u32)
        .wrapping_mul(0x8da6_b343)
        ^ (y as u32).wrapping_mul(0xd816_3841)
        ^ (z as u32).wrapping_mul(0xcb1a_b31f);
    h ^= h >> 16;
    h = h.wrapping_mul(0x45d9_f3b);
    h ^= h >> 16;
    h
}

impl World {
    /// Havada asılı duran yuvarlak bir ada üretir.
    pub fn generate_island() -> Self {
        let mut blocks = HashMap::new();
        let radius = 10;

        for x in -radius..=radius {
            for z in -radius..=radius {
                let dist = ((x * x + z * z) as f32).sqrt();
                if dist > radius as f32 {
                    continue;
                }

                // Yüzey yüksekliği: hafif dalgalı (10..=12)
                let top = 10 + (hash3(x, 0, z) % 3) as i32;
                // Kenarlara doğru incelen ada kalınlığı
                let depth = (((radius as f32 - dist) * 0.75) as i32).max(1);

                for y in (top - depth + 1)..=top {
                    let block = if y == top {
                        BlockType::Green // üst katman hep yeşil
                    } else if hash3(x, y, z) % 4 == 0 {
                        BlockType::Green // içeride seyrek yeşil benekler
                    } else {
                        BlockType::Blue
                    };
                    blocks.insert((x, y, z), block);
                }
            }
        }

        World { blocks }
    }

    pub fn is_solid(&self, x: i32, y: i32, z: i32) -> bool {
        self.blocks.contains_key(&(x, y, z))
    }

    pub fn set_block(&mut self, x: i32, y: i32, z: i32, block: Option<BlockType>) {
        match block {
            Some(b) => {
                self.blocks.insert((x, y, z), b);
            }
            None => {
                self.blocks.remove(&(x, y, z));
            }
        }
    }

    /// Oyuncunun doğacağı güvenli nokta: merkez sütunun tepesi.
    pub fn spawn_point(&self) -> Vec3 {
        for y in (0..=25).rev() {
            if self.is_solid(0, y, 0) {
                return vec3(0.5, y as f32 + 1.01, 0.5);
            }
        }
        vec3(0.5, 15.0, 0.5)
    }

    /// Bütün blokları gerçek 3B küpler olarak çizer.
    pub fn draw(&self) {
        for ((x, y, z), block) in self.blocks.iter() {
            draw_cube(
                vec3(*x as f32 + 0.5, *y as f32 + 0.5, *z as f32 + 0.5),
                Vec3::splat(1.0),
                None,
                block.color(),
            );
        }
    }
}

