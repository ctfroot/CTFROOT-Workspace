use macroquad::prelude::Vec3;

/// Voxel ızgara üzerinde DDA (Amanatides–Woo) taraması.
#[derive(Clone, Copy)]
pub struct RayHit {
 
    pub block: (i32, i32, i32), // isabet edilen blok koordinatı
    pub normal: Vec3,           // isabet edilen yüzeyin normali
    pub distance: f32,
}

/// `origin`'den `dir` yönünde en fazla `max_dist` gider,
/// dolu bir voxel bulursa isabet bilgisini döndürür.
pub fn raycast(
    origin: Vec3,
    dir: Vec3,
    max_dist: f32,
    is_solid: impl Fn(i32, i32, i32) -> bool,
) -> Option<RayHit> {
    let dir = dir.normalize();

    let mut x = origin.x.floor() as i32;
    let mut y = origin.y.floor() as i32;
    let mut z = origin.z.floor() as i32;

    let step_x = if dir.x > 0.0 { 1 } else { -1 };
    let step_y = if dir.y > 0.0 { 1 } else { -1 };
    let step_z = if dir.z > 0.0 { 1 } else { -1 };

    let inf = f32::MAX;
    let t_delta_x = if dir.x.abs() < 1e-8 { inf } else { 1.0 / dir.x.abs() };
    let t_delta_y = if dir.y.abs() < 1e-8 { inf } else { 1.0 / dir.y.abs() };
    let t_delta_z = if dir.z.abs() < 1e-8 { inf } else { 1.0 / dir.z.abs() };

    let mut t_max_x = if dir.x > 0.0 {
        (x as f32 + 1.0 - origin.x) * t_delta_x
    } else if dir.x < 0.0 {
        (origin.x - x as f32) * t_delta_x
    } else {
        inf
    };
    let mut t_max_y = if dir.y > 0.0 {
        (y as f32 + 1.0 - origin.y) * t_delta_y
    } else if dir.y < 0.0 {
        (origin.y - y as f32) * t_delta_y
    } else {
        inf
    };
    let mut t_max_z = if dir.z > 0.0 {
        (z as f32 + 1.0 - origin.z) * t_delta_z
    } else if dir.z < 0.0 {
        (origin.z - z as f32) * t_delta_z
    } else {
        inf
    };

    let mut t = 0.0f32;
    let mut normal = Vec3::ZERO;

    loop {
        if t > max_dist {
            return None;
        }
        if is_solid(x, y, z) {
            return Some(RayHit {
                block: (x, y, z),
                normal,
                distance: t,
            });
        }

        if t_max_x < t_max_y && t_max_x < t_max_z {
            x += step_x;
            t = t_max_x;
            t_max_x += t_delta_x;
            normal = Vec3::new(-step_x as f32, 0.0, 0.0);
        } else if t_max_y < t_max_z {
            y += step_y;
            t = t_max_y;
            t_max_y += t_delta_y;
            normal = Vec3::new(0.0, -step_y as f32, 0.0);
        } else {
            z += step_z;
            t = t_max_z;
            t_max_z += t_delta_z;
            normal = Vec3::new(0.0, 0.0, -step_z as f32);
        }
    }
}

