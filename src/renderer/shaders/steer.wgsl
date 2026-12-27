// The step of every particle, its light and its mark in the frame.

// A particle as a dot, in eight bytes: the pixel it is in, 16 bits each way, and its light with
// nine bits a color and a shared exponent.
struct Dot { pixel: u32, light: u32 }

@group(0) @binding(1) var<storage, read_write> places: array<vec4f>;
@group(0) @binding(2) var<storage, read_write> velocities: array<vec2u>;
@group(0) @binding(3) var<storage, read_write> dots: array<Dot>;
@group(0) @binding(4) var<storage, read_write> streaks: array<Streak>;
// The streaks' draw arguments, the count of vertices first.
@group(0) @binding(5) var<storage, read_write> drawn: array<atomic<u32>>;
@group(0) @binding(6) var gridSampler: sampler;
@group(0) @binding(7) var wrappedSampler: sampler;
@group(0) @binding(8) var grid: texture_3d<f32>;
@group(0) @binding(9) var slopes: texture_3d<f32>;
@group(0) @binding(10) var curls: texture_3d<f32>;
@group(0) @binding(11) var flows: texture_3d<f32>;
@group(0) @binding(12) var pulls: texture_3d<f32>;
@group(0) @binding(13) var satelliteGrid: texture_3d<f32>;
@group(0) @binding(14) var satelliteSlopes: texture_3d<f32>;
@group(0) @binding(15) var satelliteCurls: texture_3d<f32>;

// The share of a satellite's particles that are loose dust around it.
const dustShare = 0.35;
// The longest streak in pixels, in a frame 1440 high.
const longestStreak = 48.0;

fn isDust(number: f32) -> bool { return fract(number * 3821.0) < dustShare; }

// Where a point lies in the grids' textures, which move by u.shift a frame. Held still, the grid
// gathers a dense, slow crowd into knots on its cells, since a particle's count moves to the next
// cell only at a face.
fn gridPlace(p: vec3f) -> vec3f {
    return p / gridHalfWidth * 0.5 + 0.5 + u.shift.xyz * (1.0 / f32(gridCells));
}

// What draws a particle of a satellite back toward its middle: a spring past an uneven edge,
// wider and softer for the dust.
fn satellitePull(p: vec3f, number: f32) -> vec3f {
    let s = u.satellites[satelliteOf(number)];
    let off = p - s.middle.xyz;
    let along = dot(off, s.along.xyz);
    let across = off - along * s.along.xyz;
    let far = length(vec2f(along / s.along.w, length(across) / s.width.x));
    var edge: f32;
    var spring: f32;
    if (isDust(number)) {
        edge = 0.6 + 2.4 * fract(number * 5021.0);
        spring = 0.25;
    } else {
        edge = 0.8 + 0.5 * slowWave(off * 3.0, u.sway.z, s.width.x * 40.0);
        spring = 1.0;
    }
    let pull = -spring * max(far - edge, 0.0)
        * (along * s.along.xyz / s.along.w + across / s.width.x) / max(far, 1e-3);
    return pull / (1.0 + 0.5 * length(pull));
}

// A random heading that turns to the next over half a second. Drawn anew each frame it would only
// shake a particle in place.
fn noiseOf(key: u32) -> vec3f {
    let start = randomDirection(key + u.ticks.x * 2654435761u);
    let end = randomDirection(key + (u.ticks.x + 1u) * 2654435761u);
    let way = mix(start, end, smoothstep(0.0, 1.0, u.noise.y));
    return u.noise.x * 14.0 * u.speed.x * way / (length(way) + 1e-3);
}

// What the noise is multiplied by: less where the flow agrees with itself and where the cell's
// particles go the same way, so streams hold in a current and boil in an eddy.
fn noiseGain(flow: vec3f, v: vec3f, mean: vec3f, density: f32, agrees: f32) -> f32 {
    let gain = exp2((0.72 - agrees) / 0.15);
    let current = 0.838 * u.flow.y * flow;
    let pace = max(length(v - current), 0.25 * u.speed.x);
    let agreed = mix(0.5, saturate(length(mean - current) / pace), saturate(density / u.steer.y));
    return gain * max(1.0 + 2.0 * u.noise.z * (agreed - 0.5), 0.0);
}

// Planes stacked along an axis, each bunched, swelling and thinning at its own places.
fn sheetPull(p: vec3f) -> vec3f {
    const spacing = 0.243;
    let along = dot(p, u.sheets.xyz);
    let cell = round(along / spacing);
    let key = 4.0 * (p - along * u.sheets.xyz) + 0.9 * cell;
    let swell = exp(0.43 * slowWave(0.7 * key, u.sway.x, 3.0));
    let gap = smoothstep(0.6, 1.3, slowWave(0.45 * key + 3.1, u.sway.x, 8.0));
    let moved = 0.1 * slowWave(0.5 * key + 0.6, u.sway.x, 12.0);
    let off = along - spacing * (cell + moved);
    return -u.sheets.w * swell * (1.0 - 0.6 * gap) * off * u.sheets.xyz;
}

// What a cell far denser than the flock settles at does to a particle in it: it swims off along
// its mean motion, bent outward and to either side, and past twice that it bursts.
fn cellEscape(p: vec3f, mean: vec3f, slope: vec3f, density: f32, number: f32) -> vec3f {
    let full = u.steer.y * u.cells.w;
    if (u.cells.x <= 0.0 || density <= full) { return vec3f(0.0); }
    var swim = normalize(mean / max(length(mean), 1e-3) + 0.6 * p / max(length(p), 1e-3) + 1e-3);
    let side = select(1.0, -1.0, fract(number * 6007.0) < 0.5);
    swim = normalize(swim + u.cells.y * side * normalize(cross(swim, vec3f(0.31, 0.9, 0.3))));
    var away = u.cells.x * (1.0 - full / density) * 3.0 * swim;
    if (density > 2.0 * full) {
        let out = -slope / (length(slope) + 1e-3) + 0.5 * randomDirection(bitcast<u32>(number));
        away += u.cells.z * saturate(density / (2.0 * full) - 1.0) * 12.0 * normalize(out);
    }
    return away * u.speed.x;
}

// The velocity a step gives. Most particles stop at the top speed; the quickest quarter may run
// past it, against a drag that takes more the nearer they are to their own ceiling. Along its way
// a force counts for less than across it, so the flock turns without racing.
fn limited(v: vec3f, force: vec3f, held: vec3f, top: f32, floorSpeed: f32, number: f32) -> vec3f {
    let dt = u.frame.z;
    let was = length(v);
    let scale = min(top / 0.45, 1.0);
    var a = force;
    if (was > 1e-6) {
        let way = v / was;
        a += (scale - 1.0) * dot(a, way) * way;
    } else {
        a *= scale;
    }
    let moved = v + (a + held) * dt;
    let speed = length(moved);
    var way = vec3f(0.0, 0.0, 1.0);
    if (speed > 1e-6) { way = moved / speed; }
    let pick = saturate((fract(number * 5323.0) - 0.75) / 0.25);
    let ceiling = top * (1.0 + (u.speed.z - 1.0) * pick * pick);
    let knee = 0.88 * top;
    var next = max(speed, floorSpeed);
    if (pick <= 0.0) {
        next = min(next, top + max(was - top, 0.0) * exp(-64.0 * dt));
    } else if (speed > knee) {
        let room = max(ceiling - knee, 1e-6);
        let before = min(max(was - knee, 0.0), 0.999 * room);
        let keep = exp(-8.0 * dt);
        let pushed = (speed - knee - before) / room * (1.0 - keep) / max(8.0 * dt, 1e-6);
        let drive = atanh(before / room) * keep + pushed;
        next = knee + room * select(drive, tanh(min(drive, 20.0)), drive > 0.0);
    }
    return way * max(next, 0.0);
}

// How hard throw `which` throws a particle, 0 to 3: most a little and a few far, by their numbers and
// by a band of the flock new to each throw, so the flock never moves as one sheet.
fn throwStrength(p: vec3f, key: u32, which: u32) -> f32 {
    let across = randomDirection(which * 7919u + 1u);
    let wave = fract(1.5 * dot(p, across) + random01(which * 7919u));
    let band = smoothstep(0.0, 1.0, abs(2.0 * wave - 1.0));
    let pick = random01(key * 37u + which * 7919u);
    return 3.0 * pick * pick * pick * pick * band;
}

// What the drums do to one particle: the push, the speed it may have past its top speed, and the
// light it gets.
struct Thrown { push: vec3f, speed: f32, light: f32 }

fn thrownBy(p: vec3f, number: f32) -> Thrown {
    let struck = u.happenings.struck;
    let key = bitcast<u32>(number);
    var thrown = Thrown(vec3f(0.0), 0.0, 0.0);
    if (struck.kick.y > 0.0) {
        let which = u32(struck.kick.w);
        let strength = throwStrength(p, key, which);
        thrown.push += struck.kick.x * strength * randomDirection(key * 53u + which * 4099u);
        thrown.speed += struck.kick.y * strength;
    }
    if (struck.snare.y > 0.0) {
        let which = u32(struck.snare.w);
        let strength = throwStrength(p, key, which);
        // Along the camera's right and then its left, fanned out along its up.
        let view = u.viewProjection;
        let right = normalize(vec3f(view[0].x, view[1].x, view[2].x));
        let up = normalize(vec3f(view[0].y, view[1].y, view[2].y));
        let side = select(-1.0, 1.0, (which & 1u) == 0u);
        let way = side * right + 0.6 * dot(p, up) * up
            + random01(key * 43u + which) * randomDirection(key * 41u + which * 6007u);
        thrown.push += struck.snare.x * strength * way;
        thrown.speed += struck.snare.y * strength * length(way);
        thrown.light = struck.snare.z * min(2.0 * strength, 1.0);
    }
    for (var i = 0u; i < 2u; i++) {
        let hat = struck.hats[i];
        let which = u32(hat.w);
        // A twentieth of the flock, another each time.
        if (hat.z <= 0.0 || random01(key * 29u + which * 7919u) >= 0.05) { continue; }
        thrown.push += hat.x * randomDirection(key * 31u + which * 6101u);
        thrown.speed += hat.y;
        thrown.light = max(thrown.light, hat.z);
    }
    return thrown;
}

struct Step { velocity: vec3f, density: f32, lit: f32 }

// The velocity after a step, the density the particle read, and the light the hits add to it.
fn stepped(p: vec3f, v: vec3f, number: f32) -> Step {
    let satellite = isSatellite(number);
    let at = gridPlace(p);
    var here: vec4f;
    var slope: vec4f;
    var curl: vec3f;
    var flow: vec3f;
    var a: vec3f;
    var held = vec3f(0.0);
    // How much faster than its usual top speed the particle may go, in top speeds.
    var alarm = 0.0;
    var lit: f32;
    if (satellite) {
        here = textureSampleLevel(satelliteGrid, wrappedSampler, at, 0.0);
        slope = textureSampleLevel(satelliteSlopes, wrappedSampler, at, 0.0);
        curl = textureSampleLevel(satelliteCurls, wrappedSampler, at, 0.0).xyz;
        flow = flowAt(p, u.flowPhase.xyz, 1.7);
        lit = textureSampleLevel(flows, gridSampler, at, 0.0).w;
        a = u.steer.w * (u.flow.y * flow - v);
        held = satellitePull(p, number);
    } else {
        here = textureSampleLevel(grid, gridSampler, at, 0.0);
        slope = textureSampleLevel(slopes, gridSampler, at, 0.0);
        curl = textureSampleLevel(curls, gridSampler, at, 0.0).xyz;
        let current = textureSampleLevel(flows, gridSampler, at, 0.0);
        flow = current.xyz;
        lit = current.w;
        let pull = textureSampleLevel(pulls, gridSampler, at, 0.0);
        alarm = pull.w;
        a = pull.xyz - (u.steer.w + u.wind.w) * v;
        if (u.sheets.w > 0.0) { a += sheetPull(p); }
        // A spring past the wall, which starts inside the unit sphere and is soft, so the flock
        // thins out over a wide shell. It lies nearer on some sides than on others, or the open
        // flock would be a ball.
        let r = length(p);
        let wall = 0.86 + 0.18 * slowWave(1.4 * p / max(r, 1e-4), u.sway.z, 5.0)
            // Room for the smaller flocks to draw apart.
            + 0.4 * u.happenings.strengths.x;
        if (r > wall) { held = -6.3 * (r - wall) * p / r; }
    }
    let density = here.w;
    let mean = here.xyz / max(density, 1e-4);
    a += noiseOf(hash(bitcast<u32>(number))) * noiseGain(flow, v, mean, density, slope.w);
    a += u.sway.y * cross(curl, v);
    if (!satellite || !isDust(number)) {
        a += 8.0 * (mean - v);
        // Toward the crowd where the flock is sparser than it settles at, away where denser.
        let crowding = (u.steer.y - density) / max(u.steer.y, density);
        a += select(u.steer.z, u.steer.x, crowding > 0.0) * crowding * slope.xyz / (density + 1.0);
        a += filamentPull(p, v) / (1.0 + 2.0 * alarm)
            + cellEscape(p, mean, slope.xyz, density, number);
    }

    let phase = fract(number * 1973.0) * 6.2831853;
    let quickness = 0.65 * sin(phase + u.phases.z)
        + 0.35 * sin(1.73 * phase + 37.0 * number + u.phases.w);
    let own = exp2(u.speed.w * quickness);
    let thrown = thrownBy(p, number);
    let top = u.speed.x * own * (1.0 + alarm) + thrown.speed;
    let velocity = limited(v, a, held + thrown.push, top, u.speed.y * own, number);
    return Step(velocity, density, lit + thrown.light);
}

// `light` as nine bits a color and a five-bit exponent they share.
fn packLight(light: vec3f) -> u32 {
    let kept = clamp(light, vec3f(0.0), vec3f(65408.0));
    let exponent = max(i32(floor(log2(max(brightestOf(kept), 1e-9)))), -16) + 16;
    let parts = vec3u(min(kept * exp2(f32(24 - exponent)) + 0.5, vec3f(511.0)));
    return parts.x | (parts.y << 9u) | (parts.z << 18u) | (u32(exponent) << 27u);
}

@compute @workgroup_size(256)
fn steerParticles(@builtin(global_invocation_id) at: vec3u) {
    let id = at.x;
    if (id >= u32(u.frame.w)) { return; }
    let number = places[id].w;
    let before = places[id].xyz;
    let next = stepped(before, unpackVelocity(velocities[id]), number);
    let v = next.velocity;
    let p = before + v * u.frame.z;
    places[id] = vec4f(p, number);
    velocities[id] = packVelocity(v);

    // The forming flock is black, so its marks aren't worked out.
    if (u.stackHigh.w <= 0.0) { return; }

    dots[id].pixel = noPixel;
    let head = u.viewProjection * vec4f(p, 1.0);
    if (head.w < 0.05) { return; }
    let size = u.frame.xy;
    let traced = fract(number * 3109.0) < u.tracers.x;
    let pixel = vec2f(head.x / head.w * 0.5 + 0.5, 0.5 - head.y / head.w * 0.5) * size;
    if (!traced && (any(pixel < vec2f(0.0)) || any(pixel >= size))) { return; }

    let speed = length(v);
    var light = particleLight(number, speed, next.density, head.w, next.lit) * u.stackLow.w;
    // Dark close to the eye, where a satellite's particle would cross the frame in a stroke.
    if (isSatellite(number)) {
        light *= u.look.y * smoothstep(0.35, 1.1, head.w) * select(1.0, 2.5, isDust(number));
    }
    if (!traced) {
        dots[id] = Dot(u32(pixel.x) | (u32(pixel.y) << 16u), packLight(light));
        return;
    }

    let tail = u.viewProjection * vec4f(p - v * u.tracers.y, 1.0);
    if (tail.w < 0.05) { return; }
    let pixels = length((head.xy / head.w - tail.xy / tail.w) * size * 0.5);
    let shown = min(pixels, longestStreak * size.y / 1440.0);
    let slot = atomicAdd(&drawn[0], 2u) / 2u;
    if (slot >= arrayLength(&streaks)) { return; }
    let tinted = mix(light, u.tracerTint.rgb * brightestOf(light), u.tracerTint.w);
    streaks[slot].head = head;
    streaks[slot].tail = mix(head, vec4f(tail.xy / tail.w * head.w, head.zw),
                             shown / max(pixels, 1e-3));
    streaks[slot].color = vec4f(tinted * u.tracers.w / max(shown, 1.0), 1.0);
}
