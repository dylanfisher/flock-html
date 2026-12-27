use crate::picture::Picture;
use crate::vector::{Vec4, cross, dot, scaled, with_w};

/// Radians from the bottom of the frame to its top.
const FIELD_OF_VIEW: f32 = 1.07793;
const NEAREST: f32 = 0.05;

/// The matrix from the world to clip space, as columns, for a frame `aspect` times as wide as it
/// is high.
pub fn view_projection(picture: &Picture, aspect: f32) -> [Vec4; 4] {
    let (azimuth_sin, azimuth_cos) = picture.camera_azimuth.sin_cos();
    let (elevation_sin, elevation_cos) = picture.camera_elevation.sin_cos();
    let back = [
        elevation_cos * azimuth_sin,
        elevation_sin,
        elevation_cos * azimuth_cos,
    ];
    // Square to `back` at any azimuth, since the elevation stays short of the poles.
    let right = [azimuth_cos, 0.0, -azimuth_sin];
    let up = cross(back, right);
    let eye = scaled(back, picture.camera_distance);
    // The flock is as big as in a 16:9 frame of the same area, so a tall phone shows as much of
    // it as a wide window. In a 16:9 frame this changes nothing.
    let zoom = (aspect * 9.0 / 16.0).sqrt() / (FIELD_OF_VIEW / 2.0).tan();
    let row = |axis| with_w(axis, -dot(axis, eye));
    let (right, up, back) = (row(right), row(up), row(back));
    // The far plane is at infinity: nothing is hidden by depth, so no depth is kept.
    std::array::from_fn(|i| {
        [
            right[i] * (zoom / aspect) - back[i] * (picture.center_across / aspect),
            up[i] * zoom - back[i] * picture.center_up,
            if i == 3 { NEAREST } else { 0.0 },
            -back[i],
        ]
    })
}
