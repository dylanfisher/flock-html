//! The few vector operations the core needs.

pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];

pub fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn scaled(a: Vec3, by: f32) -> Vec3 {
    a.map(|x| x * by)
}

pub fn normalized(a: Vec3) -> Vec3 {
    scaled(a, 1.0 / dot(a, a).sqrt())
}

/// `a` with `w` as its fourth value.
pub fn with_w(a: Vec3, w: f32) -> Vec4 {
    [a[0], a[1], a[2], w]
}

pub fn mix(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}

pub fn mixed<const N: usize>(from: [f32; N], to: [f32; N], share: f32) -> [f32; N] {
    std::array::from_fn(|i| mix(from[i], to[i], share))
}

pub fn added(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
