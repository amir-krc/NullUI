// Continuous ("squircle") rounded box: distance in pixels (xy normal in yz).
// The corner reaches 1.28 r along each edge and keeps the circle's diagonal, so a
// capsule stays a true capsule. Distance form follows liquid-rust (MIT/Apache-2.0).
fn glass_shape(local: vec2<f32>, half_size: vec2<f32>, radius: f32, smoothing: f32) -> vec3<f32> {
    let limit = min(half_size.x, half_size.y);
    let r = clamp(radius, 0.0, limit);
    let reach = min(r * (1.0 + 0.28 * smoothing), limit);
    let sg = select(vec2<f32>(-1.0), vec2<f32>(1.0), local >= vec2<f32>(0.0));
    let w = abs(local) - (half_size - vec2<f32>(reach));
    if max(w.x, w.y) > 0.0 && min(w.x, w.y) > 0.0 && reach > 0.001 {
        let n = 0.693147 / -log(1.0 - 0.292893 * clamp(r / reach, 0.0, 1.0));
        let q = max(w, vec2<f32>(0.00001));
        let len = pow(pow(q.x, n) + pow(q.y, n), 1.0 / n);
        let grad = pow(q / len, vec2<f32>(n - 1.0));
        let scale = max(length(grad), 0.00001);
        return vec3<f32>((len - reach) / scale, sg * grad / scale);
    }
    let axis = select(vec2<f32>(0.0, 1.0), vec2<f32>(1.0, 0.0), w.x > w.y);
    return vec3<f32>(max(w.x, w.y) - reach, sg * axis);
}
