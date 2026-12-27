// The color and light of one particle.

// `number` is the particle's own, `rate` its speed over the top speed, and `crowd` 0 where the
// flock is loose to 1 where it is twice as dense as it settles.
fn paletteColor(palette: PaletteColors, number: f32, rate: f32, crowd: f32) -> vec3f {
    let pick = fract(number * 7919.0);
    let first = palette.first.rgb;
    let second = palette.second.rgb;
    let third = palette.third.rgb;
    let rule = i32(palette.rule.x);
    var color: vec3f;
    if (rule == 0) {
        color = select(select(third, second, pick < 0.6667), first, pick < 0.3333);
    } else {
        var most = first;
        if (rule == 2) { most = mix(first, second, smoothstep(0.0, 1.0, crowd)); }
        if (rule == 3) {
            most = mix(first, second, smoothstep(0.3, 1.1, 0.7 * rate + 0.5 * crowd));
        }
        color = select(most, third, pick < palette.rule.y);
    }
    return color * palette.rule.z;
}

// `color` on the way to white, more than half of the way as a purer hue instead, and never
// brighter than the white alone would make it. A gray has no hue to go to.
fn heated(color: vec3f, amount: f32) -> vec3f {
    let high = brightestOf(color);
    let low = darkestOf(color);
    if (high - low <= 0.05 * high) { return mix(color, vec3f(1.0), amount); }
    let vivid = 0.62 * amount;
    let pure = (color - low) / (high - low) * high;
    let hot = mix(mix(color, vec3f(1.0), amount - vivid), pure, vivid) * (1.0 + vivid);
    let cap = brightestOf(mix(color, vec3f(1.0), amount));
    return hot * min(cap / max(brightestOf(hot), 1e-6), 1.0);
}

fn particleLight(number: f32, speed: f32, density: f32, depth: f32) -> vec3f {
    let far = smoothstep(u.look.w, u.look.w + 2.2, depth);
    let rate = speed / u.speed.x;
    let crowd = saturate(density / u.steer.y - 1.0);
    var color = paletteColor(u.palette, number, rate, crowd);
    if (u.look.x < 1.0) {
        color = mix(paletteColor(u.lastPalette, number, rate, crowd), color, u.look.x);
    }
    // Toward one color near the eye and another far from it, so the flock has depth.
    let end = select(u.farTint, u.nearTint, far < 0.5);
    color = mix(color, end.rgb * brightestOf(color), end.w * abs(2.0 * far - 1.0));
    color = heated(color, 0.37 * smoothstep(0.72, 1.0, saturate(rate)) * crowd);
    let wash = u.happenings.wash;
    color = mix(color, wash.rgb * brightestOf(color), wash.w);
    // A few particles have most of the light. The mean of this over the numbers is 1.
    let law = (u.look.z + 1.0) * pow(max(number, 1e-3), u.look.z);
    // A few others glint with each hat.
    let glint = fract(number * 6323.0 + 0.37 * f32(u.ticks.x & 63u)) < 0.03;
    let shine = select(1.0, 1.0 + 9.0 * u.happenings.music.z, glint);
    return color * (shine * mix(1.0, 0.2, far) * law * (0.4 + 1.2 * saturate(rate)));
}
