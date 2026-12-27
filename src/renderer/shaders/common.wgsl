// What every pass shares: the uniforms, the grid and the random numbers. `shaders.ts` puts the
// constants that the core decides (gridCells, gridHalfWidth, orbCount, satelliteCount,
// mostClumps, mostGroups, mostPredators) before it.

// The satellites' share of the particles.
const satelliteShare = 0.2;
// Cells a side of the sort's own grid, coarser than the density's: a finer one gains nothing and
// takes a longer scan.
const sortCells = 32u;
const sortTotal = sortCells * sortCells * sortCells;
const gridTotal = u32(gridCells * gridCells * gridCells);

struct Orb { center: vec4f, axis: vec4f }
struct Satellite { middle: vec4f, along: vec4f, width: vec4f }
struct PaletteColors { first: vec4f, second: vec4f, third: vec4f, rule: vec4f }

// Laid out as `core/src/happenings.rs`.
struct Happenings {
    strengths: vec4f,
    wave: vec4f,
    lift: vec4f,
    music: vec4f,
    ripples: vec4f,
    wash: vec4f,
    predators: array<vec4f, mostPredators>,
    groups: array<vec4f, mostGroups>,
}

// Laid out as `core/src/uniforms.rs`, which says what each value is.
struct Uniforms {
    viewProjection: mat4x4f,
    frame: vec4f,
    shift: vec4f,
    steer: vec4f,
    speed: vec4f,
    flow: vec4f,
    flowPhase: vec4f,
    cloudPhase: vec4f,
    wind: vec4f,
    layers: vec4f,
    phases: vec4f,
    noise: vec4f,
    ticks: vec4u,
    filaments: vec4f,
    filamentCell: vec4i,
    cells: vec4f,
    slime: vec4f,
    sheets: vec4f,
    sway: vec4f,
    orbForce: vec4f,
    orbs: array<Orb, orbCount>,
    satellites: array<Satellite, satelliteCount>,
    palette: PaletteColors,
    lastPalette: PaletteColors,
    look: vec4f,
    nearTint: vec4f,
    farTint: vec4f,
    stackLow: vec4f,
    stackHigh: vec4f,
    tracerTint: vec4f,
    tracers: vec4f,
    happenings: Happenings,
}

@group(0) @binding(0) var<uniform> u: Uniforms;

fn hash(seed: u32) -> u32 {
    var x = seed;
    x ^= x >> 16u; x *= 0x7feb352du;
    x ^= x >> 15u; x *= 0x846ca68bu;
    x ^= x >> 16u;
    return x;
}

fn random01(seed: u32) -> f32 { return f32(hash(seed)) * (1.0 / 4294967296.0); }

fn randomDirection(seed: u32) -> vec3f {
    let drawn = hash(seed);
    let z = f32(drawn >> 16u) * (1.0 / 32768.0) - 1.0;
    let angle = f32(drawn & 65535u) * (6.2831853 / 65536.0);
    let r = sqrt(max(0.0, 1.0 - z * z));
    return vec3f(r * cos(angle), r * sin(angle), z);
}

// The cell nearest `cell` in a grid, or with `wraps` where it falls when the grid repeats.
fn nearCell(cell: vec3i, wraps: bool) -> vec3i {
    return select(clamp(cell, vec3i(0), vec3i(gridCells - 1)), cell & vec3i(gridCells - 1), wraps);
}

fn cellIndex(cell: vec3i, wraps: bool) -> u32 {
    let at = nearCell(cell, wraps);
    return u32((at.z * gridCells + at.y) * gridCells + at.x);
}

// How strong the viewer's ripples are at a place. Each is a shell that weakens as it goes.
// `farthest` is `Play::FARTHEST` in the core.
fn rippleAt(p: vec3f) -> f32 {
    const farthest = 2.0;
    let far = length(p);
    var strength = 0.0;
    for (var i = 0u; i < 4u; i++) {
        let out = u.happenings.ripples[i];
        if (out >= farthest) { continue; }
        let off = (far - out) / 0.13;
        strength += (1.0 - out / farthest) * exp(-off * off);
    }
    return strength;
}

fn isSatellite(number: f32) -> bool { return fract(number * 1429.0) < satelliteShare; }

fn satelliteOf(number: f32) -> u32 {
    let pick = fract(number * 2741.0);
    var which = 0u;
    while (which < satelliteCount - 1u && pick >= u.satellites[which].middle.w) { which++; }
    return which;
}

fn brightestOf(color: vec3f) -> f32 { return max(color.r, max(color.g, color.b)); }
fn darkestOf(color: vec3f) -> f32 { return min(color.r, min(color.g, color.b)); }

// A velocity in eight bytes, as half floats: core WebGPU has no 16-bit types in buffers.
fn packVelocity(v: vec3f) -> vec2u {
    return vec2u(pack2x16float(v.xy), pack2x16float(vec2f(v.z, 0.0)));
}

fn unpackVelocity(packed: vec2u) -> vec3f {
    return vec3f(unpack2x16float(packed.x), unpack2x16float(packed.y).x);
}
