// Draws the particles' marks into the scene, where they add up.

@group(0) @binding(1) var<storage, read> streaks: array<Streak>;

struct Mark {
    @builtin(position) position: vec4f,
    @location(0) @interpolate(flat, either) color: vec3f,
}

fn unpackLight(light: u32) -> vec3f {
    let parts = vec3u(light, light >> 9u, light >> 18u) & vec3u(511u);
    return vec3f(parts) * exp2(f32(light >> 27u) - 24.0);
}

// Every particle is one pixel, whatever its depth: that grain is what the flock looks like.
@vertex
fn dotVertex(@location(0) pixel: vec2u, @location(1) light: u32) -> Mark {
    if (pixel.x == (noPixel & 65535u)) { return Mark(vec4f(2.0, 2.0, 0.0, 1.0), vec3f(0.0)); }
    let at = (vec2f(pixel) + 0.5) / u.frame.xy * 2.0 - 1.0;
    return Mark(vec4f(at.x, -at.y, 0.0, 1.0), unpackLight(light));
}

@vertex
fn streakVertex(@builtin(vertex_index) corner: u32) -> Mark {
    let index = corner >> 1u;
    if (index >= arrayLength(&streaks)) { return Mark(vec4f(2.0, 2.0, 0.0, 1.0), vec3f(0.0)); }
    let streak = streaks[index];
    return Mark(select(streak.head, streak.tail, (corner & 1u) == 1u), streak.color.rgb);
}

@fragment
fn markFragment(mark: Mark) -> @location(0) vec4f { return vec4f(mark.color, 1.0); }
