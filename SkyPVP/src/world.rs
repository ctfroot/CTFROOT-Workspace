use std::collections::HashMap;
use macroquad::models::Vertex;
use macroquad::prelude::*;
use crate::block::BlockType;

// Ada merkezleri (x, yukseklik, z, yaricap). Ilk ada oyuncunun.
const ISLANDS: [(i32, i32, i32, i32); 6] = [
    (0, 10, 0, 11), (46, 15, -18, 7), (-40, 6, -34, 8),
    (22, 3, 48, 6), (-52, 18, 26, 7), (64, 9, 36, 5),
];

struct Island { center: Vec3, meshes: Vec<Mesh> }
pub struct World { blocks: HashMap<(i32, i32, i32), BlockType>, islands: Vec<Island> }

fn hash(x: i32, z: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x8da6_b343) ^ (z as u32).wrapping_mul(0xcb1a_b31f);
    h ^= h >> 16;
    h = h.wrapping_mul(0x45d9_f3b);
    h ^ (h >> 16)
}

impl World {
    pub fn generate(textures: &[Texture2D; 3]) -> Self {
        let mut blocks = HashMap::new();
        let mut lists = Vec::new();
        for &(cx, cy, cz, r) in &ISLANDS {
            let mut own = Vec::new();
            for dx in -r..=r {
                for dz in -r..=r {
                    let dist = ((dx * dx + dz * dz) as f32).sqrt();
                    if dist > r as f32 { continue; }
                    let (x, z) = (cx + dx, cz + dz);
                    let top = cy + (hash(x / 3, z / 3) % 2) as i32;
                    let depth = ((r as f32 - dist) * 0.9) as i32 + 1 + (hash(x, z) % 2) as i32;
                    for i in 0..=depth {
                        let kind = match i { 0 => BlockType::Grass, 1 | 2 => BlockType::Dirt, _ => BlockType::Stone };
                        blocks.insert((x, top - i, z), kind);
                        own.push((x, top - i, z));
                    }
                }
            }
            lists.push((vec3(cx as f32, cy as f32, cz as f32), own));
        }
        let islands = lists.into_iter()
            .map(|(center, own)| Island { center, meshes: build(&blocks, &own, textures) })
            .collect();
        World { blocks, islands }
    }

    pub fn is_solid(&self, x: i32, y: i32, z: i32) -> bool {
        self.blocks.contains_key(&(x, y, z))
    }

    pub fn spawn_point(&self) -> Vec3 {
        for y in (0..=25).rev() {
            if self.is_solid(0, y, 0) { return vec3(0.5, y as f32 + 1.01, 0.5); }
        }
        vec3(0.5, 15.0, 0.5)
    }

    /// Uzak ve kamera arkasindaki adalar cizilmez.
    pub fn draw(&self, cam: Vec3, forward: Vec3) {
        for island in &self.islands {
            let to = island.center - cam;
            if to.length() > 110.0 || (to.length() > 25.0 && to.normalize().dot(forward) < 0.0) { continue; }
            for m in &island.meshes { draw_mesh(m); }
        }
    }
}

/// Yalnizca gorunen yuzler; doku basina tek mesh (Macroquad siniri icin 800 yuzde bir).
fn build(blocks: &HashMap<(i32, i32, i32), BlockType>, own: &[(i32, i32, i32)], tex: &[Texture2D; 3]) -> Vec<Mesh> {
    // (komsu yonu, 4 kose) - yan yuzlerde ilk iki kose usttedir
    const FACES: [([i32; 3], [[f32; 3]; 4]); 6] = [
        ([0, 1, 0], [[0.,1.,0.], [1.,1.,0.], [1.,1.,1.], [0.,1.,1.]]),
        ([0, -1, 0], [[0.,0.,1.], [1.,0.,1.], [1.,0.,0.], [0.,0.,0.]]),
        ([1, 0, 0], [[1.,1.,1.], [1.,1.,0.], [1.,0.,0.], [1.,0.,1.]]),
        ([-1, 0, 0], [[0.,1.,0.], [0.,1.,1.], [0.,0.,1.], [0.,0.,0.]]),
        ([0, 0, 1], [[0.,1.,1.], [1.,1.,1.], [1.,0.,1.], [0.,0.,1.]]),
        ([0, 0, -1], [[1.,1.,0.], [0.,1.,0.], [0.,0.,0.], [1.,0.,0.]]),
    ];
    const UV: [(f32, f32); 4] = [(0., 0.), (1., 0.), (1., 1.), (0., 1.)];
    let tint = Color::new(1.0, 0.93, 0.86, 1.0); // gun batimi sicakligi
    let mut parts: [Vec<(Vec<Vertex>, Vec<u16>)>; 3] = Default::default();
    for &(x, y, z) in own {
        let kind = blocks[&(x, y, z)];
        for (f, (n, corners)) in FACES.iter().enumerate() {
            if blocks.contains_key(&(x + n[0], y + n[1], z + n[2])) { continue; }
            let t = match (kind, f) { (BlockType::Grass, 0) => 0, (BlockType::Stone, _) => 2, _ => 1 };
            if parts[t].last().map_or(true, |p| p.1.len() >= 4800) { parts[t].push(Default::default()); }
            let (v, i) = parts[t].last_mut().unwrap();
            let base = v.len() as u16;
            for (c, uv) in corners.iter().zip(UV) {
                v.push(Vertex::new(x as f32 + c[0], y as f32 + c[1], z as f32 + c[2], uv.0, uv.1, tint));
            }
            i.extend([0, 1, 2, 0, 2, 3].map(|k| base + k));
        }
    }
    let mut out = Vec::new();
    for (t, list) in parts.into_iter().enumerate() {
        for (vertices, indices) in list {
            out.push(Mesh { vertices, indices, texture: Some(tex[t].clone()) });
        }
    }
    out
}
