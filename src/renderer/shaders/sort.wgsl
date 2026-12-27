// The particles are kept in slices, and each frame one slice is laid out again by where its
// particles are, so neighbors in memory are neighbors in space and the steering and the drawing
// read memory close together. The slice is then added into the grid: a sample of the flock whose
// cost doesn't grow with the count, and another one each frame, so its noise averages out.

const scanLanes = 256u;

@group(0) @binding(1) var<storage, read_write> places: array<vec4f>;
@group(0) @binding(2) var<storage, read_write> velocities: array<vec2u>;
@group(0) @binding(3) var<storage, read_write> sortedPlaces: array<vec4f>;
@group(0) @binding(4) var<storage, read_write> sortedVelocities: array<vec2u>;
@group(0) @binding(5) var<storage, read_write> starts: array<atomic<u32>, sortTotal>;
@group(0) @binding(5) var<storage, read_write> counts: array<u32, sortTotal>;
@group(0) @binding(6) var<storage, read_write> sums: array<atomic<i32>>;

fn sortCell(p: vec3f) -> u32 {
    let at = (p / gridHalfWidth * 0.5 + 0.5) * f32(sortCells);
    let cell = vec3u(clamp(at, vec3f(0.0), vec3f(f32(sortCells) - 1.0)));
    return (cell.z * sortCells + cell.y) * sortCells + cell.x;
}

@compute @workgroup_size(256)
fn countSlice(@builtin(global_invocation_id) at: vec3u) {
    if (at.x >= u.ticks.z) { return; }
    atomicAdd(&starts[sortCell(places[u.ticks.y + at.x].xyz)], 1u);
}

var<workgroup> before: array<u32, scanLanes>;

// Turns each cell's count into where its first particle goes, in one workgroup.
@compute @workgroup_size(scanLanes)
fn scanCounts(@builtin(local_invocation_index) lane: u32) {
    const each = sortTotal / scanLanes;
    var sum = 0u;
    for (var i = 0u; i < each; i++) { sum += counts[lane * each + i]; }
    before[lane] = sum;
    workgroupBarrier();
    if (lane == 0u) {
        var total = 0u;
        for (var i = 0u; i < scanLanes; i++) {
            let own = before[i];
            before[i] = total;
            total += own;
        }
    }
    workgroupBarrier();
    var start = before[lane];
    for (var i = 0u; i < each; i++) {
        let own = counts[lane * each + i];
        counts[lane * each + i] = start;
        start += own;
    }
}

@compute @workgroup_size(256)
fn scatterSlice(@builtin(global_invocation_id) at: vec3u) {
    if (at.x >= u.ticks.z) { return; }
    let place = places[u.ticks.y + at.x];
    let to = atomicAdd(&starts[sortCell(place.xyz)], 1u);
    sortedPlaces[to] = place;
    sortedVelocities[to] = velocities[u.ticks.y + at.x];
}

// Puts the sorted slice back, and adds each particle's velocity and weight to its cell as whole
// numbers, which sum the same in any order.
@compute @workgroup_size(256)
fn splatSlice(@builtin(global_invocation_id) at: vec3u) {
    if (at.x >= u.ticks.z) { return; }
    let place = sortedPlaces[at.x];
    let velocity = sortedVelocities[at.x];
    places[u.ticks.y + at.x] = place;
    velocities[u.ticks.y + at.x] = velocity;
    let cell = vec3i(round((place.xyz / gridHalfWidth * 0.5 + 0.5) * f32(gridCells) - 0.5
                           + u.shift.xyz));
    // The satellites have a grid of their own, after the flock's.
    let wraps = isSatellite(place.w);
    if (!wraps && any(cell != clamp(cell, vec3i(0), vec3i(gridCells - 1)))) { return; }
    let to = (cellIndex(cell, wraps) + select(0u, gridTotal, wraps)) * 4u;
    let add = vec4i(round(vec4f(unpackVelocity(velocity), 1.0) * u.shift.w * splatScale));
    atomicAdd(&sums[to], add.x);
    atomicAdd(&sums[to + 1u], add.y);
    atomicAdd(&sums[to + 2u], add.z);
    atomicAdd(&sums[to + 3u], add.w);
}
