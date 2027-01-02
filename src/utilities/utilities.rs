pub fn ease_out(t: f32) -> f32 {
    (1.0 - (t - 1.0) * (t - 1.0)).clamp(0.0, 1.0)
}

pub fn ease_in(t: f32) -> f32 {
    (t * t).clamp(0.0, 1.0)
}

pub fn smoothstep(t: f32) -> f32 {
    (t * t * (3.0 - 2.0 * t)).clamp(0.0, 1.0)
}
