// The pull that gathers the flock into thin curved sheets, which look like bright threads seen
// edge on, with dark between them. A slowly drifting noise field draws each particle toward the
// nearest place where the field is zero. Without it a large flock is an even felt.

// The field's features per unit, the width its pull reaches in its own units, and the pull's
// spring and damping.
const filamentScale = 2.5;
const filamentCapture = 0.05;
const filamentSpring = 32.0;
const filamentDamping = 12.0;

fn filamentCorner(corner: vec3i) -> vec3f {
    let mixed = vec3u(corner) * vec3u(73856093u, 19349663u, 83492791u);
    let h = hash(mixed.x ^ mixed.y ^ mixed.z) % 12u;
    let a = select(1.0, -1.0, (h & 1u) != 0u);
    let b = select(1.0, -1.0, (h & 2u) != 0u);
    return select(select(vec3f(0.0, a, b), vec3f(a, 0.0, b), h < 8u), vec3f(a, b, 0.0), h < 4u);
}

// Gradient noise, its value in w and its slope in xyz.
fn filamentNoise(x: vec3f, moved: vec3i) -> vec4f {
    let cell = floor(x);
    let i = vec3i(cell) + moved;
    let f = x - cell;
    let s = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    let ds = 30.0 * f * f * (f * (f - 2.0) + 1.0);
    var sum = vec4f(0.0);
    for (var corner = 0; corner < 8; corner++) {
        let at = vec3i(corner & 1, (corner >> 1u) & 1, corner >> 2u);
        let gradient = filamentCorner(i + at);
        let value = dot(gradient, f - vec3f(at));
        let weight = select(1.0 - s, s, at == vec3i(1));
        let rise = select(-ds, ds, at == vec3i(1));
        let whole = weight.x * weight.y * weight.z;
        sum += vec4f(whole * gradient
                         + value * vec3f(rise.x * weight.y * weight.z,
                                         weight.x * rise.y * weight.z,
                                         weight.x * weight.y * rise.z),
                     whole * value);
    }
    return sum;
}

// A spring to the sheet that lets go a capture width away, and a damping across it, both as they
// stand at the end of the step: taken at its start, a long step swings a particle through the
// sheet faster each time.
fn filamentPull(p: vec3f, v: vec3f) -> vec3f {
    let field = filamentNoise(p * filamentScale + u.filaments.xyz, u.filamentCell.xyz);
    let slope = length(field.xyz);
    if (slope < 1e-3) { return vec3f(0.0); }
    let across = field.xyz / slope;
    let x = field.w / slope / filamentCapture;
    let strength = u.filaments.w * exp(-0.5 * x * x);
    let held = filamentDamping
        + filamentSpring * u.speed.x * (filamentScale / filamentCapture) * u.frame.z;
    let pull = strength * (filamentSpring * u.speed.x * x + held * dot(v, across))
        / (1.0 + strength * held * u.frame.z);
    return -pull * across;
}
