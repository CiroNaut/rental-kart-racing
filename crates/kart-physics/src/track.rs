//! Track shape for the physics. These sizes must match `apps/web/src/track.ts`.

// Each barrier is an ellipse: (half width in x, half length in z), in metres
const OUTER: (f32, f32) = (14.0, 22.0);
const INNER: (f32, f32) = (8.0, 16.0);
const KART_RADIUS: f32 = 0.8;

/// Where a kart touching a barrier belongs, and which way the barrier faces.
pub struct Hit {
    pub x: f32,
    pub z: f32,
    pub normal_x: f32, // unit vector pointing from the road into the barrier
    pub normal_z: f32,
}

pub fn barrier_hit(x: f32, z: f32) -> Option<Hit> {
    check(x, z, (OUTER.0 - KART_RADIUS, OUTER.1 - KART_RADIUS), 1.0)
        .or_else(|| check(x, z, (INNER.0 + KART_RADIUS, INNER.1 + KART_RADIUS), -1.0))
}

// side is 1 for the outer barrier (stay inside it), -1 for the inner one
fn check(x: f32, z: f32, (a, b): (f32, f32), side: f32) -> Option<Hit> {
    let size = ((x / a).powi(2) + (z / b).powi(2)).sqrt();
    if (size - 1.0) * side <= 0.0 {
        return None;
    }
    // Pull the point back onto the barrier
    let (x, z) = (x / size, z / size);
    let (nx, nz) = (x / (a * a) * side, z / (b * b) * side);
    let length = nx.hypot(nz);
    Some(Hit {
        x,
        z,
        normal_x: nx / length,
        normal_z: nz / length,
    })
}

/// The nearest spot in the middle of the road, facing the racing direction.
pub fn rescue_spot(x: f32, z: f32) -> (f32, f32, f32) {
    let a = (OUTER.0 + INNER.0) / 2.0;
    let b = (OUTER.1 + INNER.1) / 2.0;
    let t = (z / b).atan2(x / a);
    let heading = (-a * t.sin()).atan2(b * t.cos());
    (a * t.cos(), b * t.sin(), heading)
}