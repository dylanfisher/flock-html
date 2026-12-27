// Turns the scene the marks added up into the frame.

// The side in pixels of the blocks the light around a pixel is worked out for.
const aroundSide = 8u;

@group(0) @binding(1) var smoothSampler: sampler;
@group(0) @binding(2) var scene: texture_2d<f32>;
@group(0) @binding(3) var aroundOut: texture_storage_2d<rgba16float, write>;
@group(0) @binding(4) var arounds: texture_2d<f32>;

// The light around each block of pixels: the mean brightest channel at points on rings around it,
// the dimmer half of each ring only, so a knot raises no level beside itself.
@compute @workgroup_size(8, 8)
fn lookAround(@builtin(global_invocation_id) at: vec3u) {
    if (any(at.xy >= textureDimensions(aroundOut))) { return; }
    let size = vec2f(textureDimensions(scene));
    let pixel = (vec2f(at.xy) + 0.5) * f32(aroundSide);
    let reach = max(0.015 * size.y, 1.0);
    var sum = 0.0;
    for (var ring = 0u; ring < 4u; ring++) {
        var high = vec4f(0.0);
        var whole = 0.0;
        for (var index = 0u; index < 8u; index++) {
            let angle = (f32(index) * 0.25 + f32(ring) * 0.0625) * 3.14159265;
            let point = pixel + (0.8 + 0.1333 * f32(ring)) * reach * vec2f(cos(angle), sin(angle));
            // The corner of four pixels, which the sampler averages.
            let light = brightestOf(
                textureSampleLevel(scene, smoothSampler, round(point) / size, 0.0).rgb);
            whole += light;
            high = max(high, min(vec4f(1e5, high.xyz), vec4f(light)));
        }
        sum += max(whole - dot(high, vec4f(1.0)), 0.0);
    }
    textureStore(aroundOut, at.xy, vec4f(min(sum / 16.0, 60000.0)));
}

const knee = 0.691;
// The brightest light the frame has room for, where 1 is the white of a page. Past 1, the frame is a
// float one, which takes its light encoded and shows it brighter than white.
override peak = 1.0;
override room = peak - knee;

// Inside a dense body, lights a pixel by how it stands against the light around it, so folds and
// strands show in the range the screen has instead of all at its white. Its white comes down less
// than its color, so the shading isn't gray.
fn dense(light: vec3f, around: f32) -> vec3f {
    let brightest = brightestOf(light);
    if (around <= knee || brightest <= 0.0) { return light; }
    let passed = log(around / knee);
    let share = smoothstep(0.0, 1.0, passed);
    let level = knee + room * (1.15 + 0.35 * passed);
    let usual = 1.7 * around;
    let shade = pow(brightest / usual, 0.6);
    let top = brightest * pow(min(level * shade / brightest, 1.0), share);
    let low = max(darkestOf(light), 0.0);
    let kept = pow(mix(1.0, min(level / usual, 1.0), share), 0.25)
        * min(mix(1.0, shade, share), 1.6);
    let white = min(low * kept, brightest);
    return (light - low + white) * (top / max(brightest - low + white, 1e-6));
}

// The curve of sRGB, which goes on past white.
fn encoded(light: vec3f) -> vec3f {
    let curved = 1.055 * pow(max(light, vec3f(0.0)), vec3f(1.0 / 2.4)) - 0.055;
    return select(curved, 12.92 * light, light <= vec3f(0.0031308));
}

// One triangle that covers the frame.
@vertex
fn screenVertex(@builtin(vertex_index) id: u32) -> @builtin(position) vec4f {
    let corner = vec2f(f32((id << 1u) & 2u), f32(id & 2u));
    return vec4f(corner * 2.0 - 1.0, 0.0, 1.0);
}

@fragment
fn toneFragment(@builtin(position) at: vec4f) -> @location(0) vec4f {
    var light = clamp(textureLoad(scene, vec2i(at.xy), 0).rgb, vec3f(0.0), vec3f(60000.0));
    var brightest = brightestOf(light);
    if (brightest <= 0.0) { return vec4f(0.0, 0.0, 0.0, 1.0); }
    // Dims the middle tones, so the bright ones stand out on a screen with no extra range.
    if (peak <= 1.0) { light *= mix(0.5, 1.0, smoothstep(0.0, 1.8, brightest)); }
    brightest = brightestOf(light);
    // Where bright pixels stack up, takes some white out and turns them along the palette's run of
    // colors, so an overlap reads as color.
    if (brightest > knee) {
        let t = smoothstep(knee, knee + 1.0, brightest);
        light -= darkestOf(light) * 0.255 * t;
        let run = mix(u.stackLow.rgb, u.stackHigh.rgb, t);
        light = mix(light, run * brightestOf(light), 0.12 * t);
    }
    let blocks = vec2f(textureDimensions(arounds)) * f32(aroundSide);
    light = dense(light, textureSampleLevel(arounds, smoothSampler, at.xy / blocks, 0.0).r);
    brightest = brightestOf(light);
    // Past the knee, nears the peak and never reaches it, so a gradient there doesn't
    // flatten.
    if (brightest > knee) {
        light *= (knee + room * (1.0 - exp(-(brightest - knee) / room))) / brightest;
    }
    light *= u.stackHigh.w;
    if (peak > 1.0) { light = encoded(light); }
    return vec4f(light, 1.0);
}
