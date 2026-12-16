use macroquad::models::Vertex;
use macroquad::prelude::*;

/// Gun batimi gokyuzu: kose renkli kubbe + gunes. Shader yok.
pub struct Sky { dome: Mesh, sun: Mesh }

fn sun_dir() -> Vec3 { vec3(0.35, 0.12, -0.93).normalize() }

fn mix(a: Vec3, b: Vec3, t: f32) -> Vec3 { a.lerp(b, t.clamp(0.0, 1.0)) }

fn sky_color(d: Vec3) -> Color {
    let h = d.y;
    let facing = d.dot(sun_dir()).max(0.0);
    let horizon = mix(vec3(0.66, 0.34, 0.52), vec3(1.0, 0.52, 0.18), facing * facing);
    let mut c = if h >= 0.0 {
        let low = mix(horizon, vec3(0.95, 0.42, 0.50), h / 0.18);
        let mid = mix(low, vec3(0.45, 0.28, 0.62), (h - 0.18) / 0.27);
        mix(mid, vec3(0.09, 0.12, 0.36), (h - 0.45) / 0.55)
    } else {
        mix(horizon, vec3(0.16, 0.10, 0.28), -h / 0.4)
    };
    c = mix(c, vec3(1.0, 0.78, 0.35), facing.powf(12.0) * 0.7);
    Color::new(c.x, c.y, c.z, 1.0)
}

impl Sky {
    pub fn new() -> Self {
        const SEG: u16 = 32;
        const RING: u16 = 24;
        let (mut v, mut i) = (Vec::new(), Vec::new());
        for r in 0..=RING {
            let s = r as f32 / RING as f32 * 2.0 - 1.0;
            let el = s * s.abs() * std::f32::consts::FRAC_PI_2; // ufukta daha sik
            for a in 0..=SEG {
                let az = a as f32 / SEG as f32 * std::f32::consts::TAU;
                let d = vec3(el.cos() * az.cos(), el.sin(), el.cos() * az.sin());
                let p = d * 500.0;
                v.push(Vertex::new(p.x, p.y, p.z, 0.0, 0.0, sky_color(d)));
            }
        }
        for r in 0..RING {
            for a in 0..SEG {
                let p = r * (SEG + 1) + a;
                let q = p + SEG + 1;
                i.extend([p, p + 1, q + 1, p, q + 1, q]);
            }
        }
        let dome = Mesh { vertices: v, indices: i, texture: None };

        // Gunes diski ve halesi
        let d = sun_dir();
        let right = d.cross(Vec3::Y).normalize();
        let up = right.cross(d);
        let (mut v, mut i) = (Vec::new(), Vec::new());
        for (radius, inner, outer) in [
            (90.0, Color::new(1.0, 0.6, 0.25, 0.55), Color::new(1.0, 0.4, 0.3, 0.0)),
            (24.0, Color::new(1.0, 0.97, 0.80, 1.0), Color::new(1.0, 0.75, 0.30, 1.0)),
        ] {
            let base = v.len() as u16;
            let c = d * 450.0;
            v.push(Vertex::new(c.x, c.y, c.z, 0.0, 0.0, inner));
            for k in 0..=SEG {
                let a = k as f32 / SEG as f32 * std::f32::consts::TAU;
                let p = c + (right * a.cos() + up * a.sin()) * radius;
                v.push(Vertex::new(p.x, p.y, p.z, 0.0, 0.0, outer));
            }
            for k in 0..SEG { i.extend([base, base + 1 + k, base + 2 + k]); }
        }
        Sky { dome, sun: Mesh { vertices: v, indices: i, texture: None } }
    }

    /// Kubbe kamerayla birlikte tasinir, boylece sonsuz uzakta gorunur.
    pub fn draw(&mut self, cam: Vec3, last: &mut Vec3) {
        let delta = cam - *last;
        for v in self.dome.vertices.iter_mut().chain(self.sun.vertices.iter_mut()) { v.position += delta; }
        *last = cam;
        draw_mesh(&self.dome);
        draw_mesh(&self.sun);
    }
}
