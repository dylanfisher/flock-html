// What the steering reads about a place, worked out once a cell of the grid.

@group(0) @binding(1) var<storage, read> sums: array<vec4i>;
@group(0) @binding(2) var grid: texture_3d<f32>;
@group(0) @binding(3) var<storage, read> slimeBefore: array<f32>;
@group(0) @binding(4) var<storage, read_write> slimeAfter: array<f32>;
@group(0) @binding(5) var gathered: texture_storage_3d<rgba16float, write>;
@group(0) @binding(6) var gatheredSatellites: texture_storage_3d<rgba16float, write>;
@group(0) @binding(5) var slopes: texture_storage_3d<rgba16float, write>;
@group(0) @binding(6) var curls: texture_storage_3d<rgba16float, write>;
@group(0) @binding(7) var flows: texture_storage_3d<rgba16float, write>;
@group(0) @binding(8) var pulls: texture_storage_3d<rgba16float, write>;

fn cellCenter(cell: vec3u) -> vec3f {
    return ((vec3f(cell) - u.shift.xyz + 0.5) / f32(gridCells) * 2.0 - 1.0) * gridHalfWidth;
}

// The mean velocity times the density, and the density, for the flock and for its satellites.
@compute @workgroup_size(4, 4, 4)
fn gatherGrids(@builtin(global_invocation_id) cell: vec3u) {
    let at = cellIndex(vec3i(cell), false);
    textureStore(gathered, cell, vec4f(sums[at]) / splatScale);
    textureStore(gatheredSatellites, cell, vec4f(sums[at + gridTotal]) / splatScale);
}

fn velocityIn(cell: vec3i, wraps: bool) -> vec3f {
    let sum = textureLoad(grid, nearCell(cell, wraps), 0);
    return sum.xyz / max(sum.w, 0.25);
}

fn densityIn(cell: vec3i, wraps: bool) -> f32 {
    return textureLoad(grid, nearCell(cell, wraps), 0).w;
}

struct SlopeAndCurl { slope: vec3f, curl: vec3f }

// How much the density and the mean velocity change along `way`.
fn slopeAlong(cell: vec3i, way: vec3i, wraps: bool) -> f32 {
    return densityIn(cell + 2 * way, wraps) - densityIn(cell - 2 * way, wraps);
}

fn changeAlong(cell: vec3i, way: vec3i, wraps: bool) -> vec3f {
    return velocityIn(cell + way, wraps) - velocityIn(cell - way, wraps);
}

// The slope of the density and the curl of the mean velocity in a cell.
fn slopeAndCurl(cell: vec3i, wraps: bool) -> SlopeAndCurl {
    const x = vec3i(1, 0, 0);
    const y = vec3i(0, 1, 0);
    const z = vec3i(0, 0, 1);
    const width = 2.0 * gridHalfWidth / f32(gridCells);
    let slope = vec3f(slopeAlong(cell, x, wraps), slopeAlong(cell, y, wraps),
                      slopeAlong(cell, z, wraps)) / (4.0 * width);
    let alongX = changeAlong(cell, x, wraps);
    let alongY = changeAlong(cell, y, wraps);
    let alongZ = changeAlong(cell, z, wraps);
    let curl = vec3f(alongY.z - alongZ.y, alongZ.x - alongX.z, alongX.y - alongY.x)
        / (2.0 * width);
    return SlopeAndCurl(slope, curl);
}

// The satellites' grid, which reads as the flock's does.
@compute @workgroup_size(4, 4, 4)
fn fillSatelliteFields(@builtin(global_invocation_id) at: vec3u) {
    let found = slopeAndCurl(vec3i(at), true);
    textureStore(slopes, at, vec4f(found.slope, 0.72));
    textureStore(curls, at, vec4f(found.curl, 0.0));
}

// How well the flow agrees around `p`: the length of the sum of it at four points over the sum of
// their lengths. High in a current, low in an eddy.
fn flowAgreement(p: vec3f) -> f32 {
    let reach = 0.577 / u.flow.x;
    let a = flowAt(p + reach * vec3f(-1.0, -1.0, -1.0), u.flowPhase.xyz, u.flow.x);
    let b = flowAt(p + reach * vec3f(1.0, -1.0, 1.0), u.flowPhase.xyz, u.flow.x);
    let c = flowAt(p + reach * vec3f(-1.0, 1.0, 1.0), u.flowPhase.xyz, u.flow.x);
    let d = flowAt(p + reach * vec3f(1.0, 1.0, -1.0), u.flowPhase.xyz, u.flow.x);
    return length(a + b + c + d) / max(length(a) + length(b) + length(c) + length(d), 1e-4);
}

// An orb pushes out what is inside its shell, pulls in what is past it, and turns what is near
// around its axis, so particles gather around it and not on it.
fn orbPull(p: vec3f, orb: Orb) -> vec3f {
    const shell = 2.3;
    const reach = 7.4;
    let offset = p - orb.center.xyz;
    let far = max(length(offset), 1e-5);
    let outward = offset / far;
    let x = far / orb.center.w;
    let strength = orb.axis.w * exp(-(x / reach) * (x / reach));
    let radial = u.orbForce.y * max(shell - x, 0.0) - u.orbForce.x * max(x - shell, 0.0);
    let around = u.orbForce.z * min(x / shell, 1.0);
    return strength * (radial * outward + around * cross(orb.axis.xyz, outward));
}

// A wave that rolls through the flock: each place goes round in a circle, a little later the
// further along it lies.
fn wavePull(p: vec3f) -> vec4f {
    let h = u.happenings;
    let angle = dot(p, h.wave.xyz) * h.wave.w - h.strengths.w;
    return h.strengths.y
        * vec4f(1.6 * (sin(angle) * h.lift.xyz + 0.7 * cos(angle) * h.wave.xyz), 1.3);
}

// Draws each place to the nearest of the smaller flocks, past the size one of them has.
fn splitPull(p: vec3f) -> vec4f {
    var way = vec3f(0.0);
    var nearest = 1e6;
    for (var i = 0u; i < mostGroups; i++) {
        let group = u.happenings.groups[i];
        let off = group.xyz - p;
        if (group.w > 0.0 && length(off) < nearest) {
            nearest = length(off);
            way = off;
        }
    }
    let past = smoothstep(0.2, 0.6, nearest);
    return u.happenings.strengths.x * past * vec4f(1.3 * way / max(nearest, 1e-3), 1.0)
        * vec4f(vec3f(0.7 + 0.5 * u.happenings.strengths.z), u.happenings.strengths.z);
}

// Drives the flock out of a predator's way, hard beside it and less further off.
fn predatorPush(p: vec3f, predator: vec4f) -> vec4f {
    let off = p - predator.xyz;
    let far = length(off);
    let fear = predator.w * exp(-(far / 0.36) * (far / 0.36));
    return fear * vec4f(4.5 * off / max(far, 1e-3), 3.5);
}

// The music's: a drop throws the flock out from its middle, and before one it is drawn together. The
// viewer's swirl turns it.
fn musicPull(p: vec3f) -> vec4f {
    let swirl = u.happenings.music.xyz;
    let burst = u.happenings.music.w;
    let gather = u.happenings.lift.w;
    let out = p / max(length(p), 0.05);
    let twist = 3.5 * cross(swirl, p);
    return vec4f(7.0 * burst * out + twist - 2.2 * gather * p,
                 1.3 * length(swirl) + 4.0 * burst + 0.8 * gather);
}

// What the kicks' waves do at a place: `push` as a pull, `light` where a front is, and `dark` the
// share of its light the middle loses. A front carries what it passes outward and leaves it a little
// further out, so the push is out ahead of it and back in behind.
struct Waves { push: vec4f, light: f32, dark: f32 }

fn wavesAt(p: vec3f) -> Waves {
    // `Strikes::WAVE_SPEED` in the core, over the width of a front.
    const width = 0.4;
    const pace = 3.2 / width;
    let far = length(p);
    let out = p / max(far, 1e-4);
    var found = Waves(vec4f(0.0), 0.0, 0.0);
    for (var i = 0u; i < 4u; i++) {
        let wave = u.happenings.struck.waves[i];
        if (wave.y <= 0.0) { continue; }
        let across = (far - wave.x) / width;
        let risen = 1.0 - exp(-wave.x / (0.5 * width));
        let bump = exp(-across * across);
        let carried = risen * wave.y * pace * 0.5642 * bump;
        found.push += vec4f(2.0 * across * pace * carried * out, carried / u.speed.x);
        found.light = max(found.light,
                          wave.z * risen * max((1.0 - 2.0 * across * across) * bump, 0.0));
        found.dark = max(found.dark, wave.w * exp(-(far / 0.55) * (far / 0.55)));
    }
    return found;
}

// The light of the flashes at a place. Each lights an uneven patch where it starts, and from it thin
// arms run out along the lines where two slow noises are both near 0, each as far as it happens to.
fn flashesAt(p: vec3f) -> f32 {
    const speed = 4.5;
    var light = 0.0;
    for (var i = 0u; i < 4u; i++) {
        let size = u.happenings.struck.flashSizes[i];
        if (size <= 0.0) { continue; }
        let start = u.happenings.struck.flashes[i];
        let far = length(p - start.xyz);
        // Its own noise, by where it started.
        let own = 40.0 * (start.x + 1.7 * start.y + 2.9 * start.z);
        let first = slowWave(3.6 * p, 0.0, own);
        let second = slowWave(3.6 * p.yzx + 1.3, 0.0, 1.9 * own);
        let since = start.w - far * (1.0 + 0.35 * first) / speed;
        if (since <= 0.0) { continue; }
        let vigor = smoothstep(-0.5, 0.9, slowWave(1.9 * p.zxy, 0.0, 0.7 * own));
        let arm = exp(-(first * first + second * second) / 0.09);
        let edge = far / (0.26 * (1.0 + 0.3 * second));
        let core = 10.0 * exp(-edge * edge);
        let arms = 9.0 * arm * vigor * exp(-far / 0.7);
        light += size * (core + arms) * smoothstep(0.0, 0.02, since) * exp(-since / 0.13);
    }
    return light;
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

// What the viewer's hands do at a place: a pull as the others, and a light. A finger reaches all that
// lies under it, from the eye on. It carries that along, and draws the flock to it or pushes it off.
struct Handling { pull: vec4f, light: f32 }

fn handledAt(p: vec3f) -> Handling {
    let handled = u.happenings.handled;
    var found = Handling(handled.lean, 0.0);
    for (var i = 0u; i < fingerCount; i++) {
        let moved = handled.moves[i];
        if (moved.w <= 0.0) { continue; }
        let place = handled.places[i];
        let way = normalize(place.xyz - handled.eye.xyz);
        let off = p - handled.eye.xyz;
        let aside = length(off - dot(off, way) * way);
        let under = exp(-(aside / 0.3) * (aside / 0.3));
        let toward = place.xyz - p;
        let far = length(toward);
        // It draws from further off than it pushes.
        let reach = select(0.45, 0.9, place.w > 0.0);
        let drawn = 7.0 * place.w * exp(-(far / reach) * (far / reach));
        found.pull += vec4f(
            12.0 * under * moved.xyz + drawn * toward / max(far, 0.12),
            1.2 * under * length(moved.xyz) / u.speed.x + 0.8 * abs(drawn));
        found.light += moved.w * (1.6 * under + 0.12 * abs(drawn));
    }
    return found;
}

// The viewer's ripples throw what they pass outward.
fn ripplePull(p: vec3f) -> vec4f {
    return rippleAt(p) * vec4f(13.0 * p / max(length(p), 0.05), 6.0);
}

// Fills, for each cell: the density's slope, and in w how well the flow agrees there; the flow, and
// in w how much light the hits add there, as a share of a particle's own; every pull that depends on
// the place alone, and in w how alarmed a particle is there; and the curl of the mean velocity.
@compute @workgroup_size(4, 4, 4)
fn fillFields(@builtin(global_invocation_id) at: vec3u) {
    let cell = vec3i(at);
    let found = slopeAndCurl(cell, false);
    let center = cellCenter(at);
    textureStore(slopes, at, vec4f(found.slope, flowAgreement(center)));
    textureStore(curls, at, vec4f(found.curl, 0.0));

    let flow = flowAt(center, u.flowPhase.xyz, u.flow.x);
    let waves = wavesAt(center);
    let handling = handledAt(center);
    let lit = waves.light + flashesAt(center) + 2.5 * rippleAt(center) + handling.light;
    textureStore(flows, at, vec4f(flow, (1.0 - waves.dark) * (1.0 + lit) - 1.0));

    // The wind blows one way in one layer and back in the next, so it draws the flock out without
    // carrying it off, and a slow, large curl bends it.
    let stacked = dot(center, u.layers.xyz) * u.layers.w;
    let shear = (sin(stacked + u.phases.x) + 0.6 * sin(1.9 * stacked + u.phases.y)) / 1.6;
    let drift = u.wind.xyz * shear
        + length(u.wind.xyz) * u.flow.w * flowAt(center, u.cloudPhase.xyz, u.flow.z);
    var pull = u.steer.w * u.flow.y * flow + u.wind.w * drift - u.noise.w * center;
    for (var i = 0u; i < orbCount; i++) { pull += orbPull(center, u.orbs[i]); }

    // Slime: the density's average over its memory, which spreads to the cells beside it.
    // Particles follow it up its slope, but not into a cell that is already crowded.
    if (u.slime.x > 0.0) {
        var around = 0.0;
        var climb = vec3f(0.0);
        for (var i = 0; i < 3; i++) {
            var way = vec3i(0);
            way[i] = 1;
            let ahead = slimeBefore[cellIndex(cell + way, false)];
            let behind = slimeBefore[cellIndex(cell - way, false)];
            around += (ahead + behind) / 6.0;
            climb[i] = (ahead - behind) * f32(gridCells) / (4.0 * gridHalfWidth);
        }
        let own = cellIndex(cell, false);
        let dt = u.frame.z;
        let density = densityIn(cell, false);
        let slime = mix(slimeBefore[own], around, 1.0 - exp(-dt / 0.07)) * u.slime.y
            + min(density / u.steer.y, 2.0) * u.slime.z * dt;
        slimeAfter[own] = min(slime, 4.0);
        let room = 1.0 - smoothstep(0.5 * u.steer.y, 1.2 * u.steer.y, density);
        pull += u.slime.x * room * u.speed.x * 4.0 * climb / (length(climb) + 0.2);
    }
    var stir = musicPull(center) + waves.push + handling.pull + ripplePull(center);
    if (u.happenings.strengths.x > 0.0) { stir += splitPull(center); }
    if (u.happenings.strengths.y > 0.0) { stir += wavePull(center); }
    for (var i = 0u; i < mostPredators; i++) {
        let predator = u.happenings.predators[i];
        if (predator.w > 0.0) { stir += predatorPush(center, predator); }
    }
    textureStore(pulls, at, vec4f(pull, 0.0) + stir);
}
