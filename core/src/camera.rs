use crate::picture::Picture;
use crate::pilot::{eye, heading, view};
use crate::vector::{Vec3, Vec4, added, cross, dot, scaled, with_w};

/// Radians from the bottom of the frame to its top.
const FIELD_OF_VIEW: f32 = 1.07793;
const NEAREST: f32 = 0.05;

/// The ways to the right of the frame, to its top and out of it toward the viewer.
pub fn axes(picture: &Picture) -> (Vec3, Vec3, Vec3) {
    let [azimuth, elevation] = view(picture);
    let back = heading(azimuth, elevation);
    // Square to `back` at any azimuth, since the elevation stays short of the poles.
    let right = [azimuth.cos(), 0.0, -azimuth.sin()];
    (right, cross(back, right), back)
}

/// The flock is as big as in a 16:9 frame of the same area, so a tall phone shows as much of it as a
/// wide window. In a 16:9 frame this changes nothing.
fn zoom(aspect: f32) -> f32 {
    (aspect * 9.0 / 16.0).sqrt() / (FIELD_OF_VIEW / 2.0).tan()
}

/// The place under `at`, from -1 to 1 across the frame and up it, as far from the camera as what it
/// looks at.
pub fn under(picture: &Picture, aspect: f32, at: [f32; 2]) -> Vec3 {
    let (right, up, back) = axes(picture);
    let far = picture.camera_distance.max(0.5);
    let across = (at[0] * aspect - picture.center_across) * far / zoom(aspect);
    let over = (at[1] - picture.center_up) * far / zoom(aspect);
    let middle = added(eye(picture), scaled(back, -far));
    added(middle, added(scaled(right, across), scaled(up, over)))
}

/// The matrix from the world to clip space, as columns, for a frame `aspect` times as wide as it
/// is high.
pub fn view_projection(picture: &Picture, aspect: f32) -> [Vec4; 4] {
    let (right, up, back) = axes(picture);
    let eye = eye(picture);
    let zoom = zoom(aspect);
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
