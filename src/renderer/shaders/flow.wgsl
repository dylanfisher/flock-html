// The slow current that stirs the flock.

// An ABC flow, which has no sources or sinks, so it stirs the flock without bunching it. Its mean
// over the unit ball is taken out, or it would carry the flock off its center: the mean of
// sin(kx + φ) there is sin φ · 3(sin k − k cos k)/k³, and of the cosine the same with cos φ.
// `phase` is wrapped at 2π and every term takes it once, so the wrap shows nowhere.
fn flowAt(p: vec3f, phase: vec3f, k: f32) -> vec3f {
    let sines = sin(p.zxy * k + phase.xzy);
    let cosines = cos(p.yzx * k + phase.yxz);
    let ballMean = 3.0 * (sin(k) - k * cos(k)) / (k * k * k);
    let v = sines + cosines - ballMean * (sin(phase.xzy) + cos(phase.yxz));
    let r = p.yzx * 4.3 + vec3f(1.7, 0.3, 2.9);
    let ripple = sin(r.zxy - phase.yxz) + cos(r.yzx + phase.zyx);
    return (v + 0.15 * ripple.zxy) * (1.0 / 2.3);
}

// About -1 to 1: three waves along fixed ways, each turned by a whole multiple of the phase `t`,
// so a phase wrapped at 2π leaves no jump.
fn slowWave(x: vec3f, t: f32, seed: f32) -> f32 {
    return 0.6 * (sin(dot(x, vec3f(1.31, 0.67, -0.92)) + t + seed)
                  + sin(dot(x, vec3f(-0.58, 1.19, 0.83)) - 2.0 * t + 1.7 * seed)
                  + sin(dot(x, vec3f(0.79, -1.07, 1.23)) + 3.0 * t + 2.9 * seed));
}
