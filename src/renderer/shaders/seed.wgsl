// Places the first particles, and later adds more to a flock that has formed.

struct StartClump { center: vec4f, along: vec4f, across: vec4f, thin: vec4f, spin: vec4f }

@group(0) @binding(1) var<storage, read_write> places: array<vec4f>;
@group(0) @binding(2) var<storage, read_write> velocities: array<vec2u>;
@group(0) @binding(3) var<uniform> clumps: array<StartClump, mostClumps>;
// The first particle and the end of those to make, the seed, and the particles in a slice.
@group(0) @binding(4) var<uniform> batch: vec4u;

// A point in the unit ball, from three numbers in [0, 1).
fn inBall(a: f32, b: f32, c: f32) -> vec3f {
    let z = a * 2.0 - 1.0;
    let angle = b * 6.2831853;
    let r = sqrt(max(0.0, 1.0 - z * z));
    return vec3f(r * cos(angle), r * sin(angle), z) * pow(c, 1.0 / 3.0);
}

@compute @workgroup_size(256)
fn seedParticles(@builtin(global_invocation_id) at: vec3u) {
    let id = batch.x + at.x;
    if (id >= batch.y) { return; }
    let key = id * 5u + 100u + batch.z;
    let share = random01(key + 5u);
    var clump = 0u;
    while (clump < mostClumps - 1u && share >= clumps[clump].center.w) { clump++; }
    let c = clumps[clump];
    var b = inBall(random01(key + 1u), random01(key + 2u), random01(key + 3u));
    // Gathered to the middle, so no clump has a hard edge.
    b *= sqrt(length(b) + 0.001);
    var offset = c.along.xyz * b.x + c.across.xyz * b.y + c.thin.xyz * b.z;
    var place = c.center.xyz + offset;
    place *= min(1.0, 0.95 / max(length(place), 0.001));
    let number = random01(key + 4u);
    if (isSatellite(number)) {
        let s = u.satellites[satelliteOf(number)];
        place = s.middle.xyz + s.along.w * b.x * s.along.xyz + s.width.x * b;
        offset = vec3f(0.0);
    }
    places[id] = vec4f(place, number);
    velocities[id] = packVelocity(cross(c.spin.xyz, offset));
}

// Copies slices of the flock into new ones. A copy lies a pixel or so from its original, and its
// number differs in the last bits, which hold its slice. The noise is keyed on all of the
// number's bits, so it parts the two within seconds, while their colors stay alike.
@compute @workgroup_size(256)
fn cloneParticles(@builtin(global_invocation_id) at: vec3u) {
    let id = batch.x + at.x;
    if (id >= batch.y) { return; }
    let original = places[id % batch.x];
    var number = bitcast<f32>((bitcast<u32>(original.w) & ~15u) | ((id / batch.w) & 15u));
    // Near a boundary those bits would send a particle across the flock to a satellite.
    if (isSatellite(number) != isSatellite(original.w)) { number = original.w; }
    let nudge = 0.004 * random01(id + batch.z) * randomDirection(id * 3u + batch.z);
    places[id] = vec4f(original.xyz + nudge, number);
    velocities[id] = velocities[id % batch.x];
}
