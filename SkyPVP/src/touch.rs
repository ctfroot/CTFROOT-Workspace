use std::collections::HashMap;
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Role { Forward, Look, Other }

#[derive(Default)]
pub struct Input { pub forward: bool, pub jump: bool, pub look: Vec2, pub camera: bool, pub pause: bool, pub resume: bool }

#[derive(Default)]
pub struct Controls { fingers: HashMap<u64, (Role, Vec2)> }

// (merkez, yaricap): ileri, zipla, kamera, duraklat
fn buttons() -> [(Vec2, f32); 4] {
    let (w, h) = (screen_width(), screen_height());
    let u = h.min(w) / 10.0;
    [(vec2(u * 2.2, h - u * 2.2), u * 1.3), (vec2(w - u * 2.2, h - u * 2.2), u * 1.2),
     (vec2(w - u * 3.0, u), u * 0.65), (vec2(w - u * 1.2, u), u * 0.65)]
}

fn resume_rect() -> Rect {
    let (w, h) = (screen_width(), screen_height());
    Rect::new(w * 0.3, h * 0.48, w * 0.4, h * 0.16)
}

impl Controls {
    pub fn read(&mut self, paused: bool) -> Input {
        let mut out = Input::default();
        let b = buttons();
        for t in touches() {
            let p = t.position;
            let hit = |k: usize| p.distance(b[k].0) <= b[k].1;
            match t.phase {
                TouchPhase::Started => {
                    let mut role = Role::Other;
                    if paused { out.resume |= resume_rect().contains(p); }
                    else if hit(0) { role = Role::Forward; }
                    else if hit(1) { out.jump = true; }
                    else if hit(2) { out.camera = true; }
                    else if hit(3) { out.pause = true; }
                    else { role = Role::Look; }
                    self.fingers.insert(t.id, (role, p));
                }
                TouchPhase::Ended | TouchPhase::Cancelled => { self.fingers.remove(&t.id); }
                _ => {
                    if let Some((role, last)) = self.fingers.get_mut(&t.id) {
                        if *role == Role::Look { out.look += (p - *last) * (720.0 / screen_height()); }
                        *last = p;
                    }
                }
            }
        }
        if paused || out.pause { self.fingers.clear(); }
        out.forward = self.fingers.values().any(|f| f.0 == Role::Forward);
        out
    }
}

pub fn draw_hud(input: &Input, paused: bool) {
    let (w, h) = (screen_width(), screen_height());
    if paused {
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.05, 0.02, 0.1, 0.65));
        let r = resume_rect();
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(1.0, 0.55, 0.25, 0.9));
        let s = r.h * 0.5;
        for (text, y) in [("DURAKLATILDI", h * 0.35), ("DEVAM ET", r.y + r.h * 0.65)] {
            let m = measure_text(text, None, s as u16, 1.0);
            draw_text(text, (w - m.width) / 2.0, y, s, WHITE);
        }
        return;
    }
    for (k, (c, r)) in buttons().into_iter().enumerate() {
        let a = if k == 0 && input.forward { 0.5 } else { 0.25 };
        draw_circle(c.x, c.y, r, Color::new(0.0, 0.0, 0.0, a));
        let s = r * 0.45;
        match k {
            0 | 1 => draw_triangle(c + vec2(0.0, -s), c + vec2(-s, s * 0.7), c + vec2(s, s * 0.7), if k == 0 { WHITE } else { GOLD }),
            2 => draw_circle_lines(c.x, c.y, s, 4.0, WHITE),
            _ => for dx in [-s * 0.7, s * 0.2] { draw_rectangle(c.x + dx, c.y - s, s * 0.5, s * 2.0, WHITE) },
        }
    }
}
