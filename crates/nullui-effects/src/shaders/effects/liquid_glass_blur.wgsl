// Frost: two box downsamples to quarter resolution, then a dense separable Gaussian.
// Every source texel inside the kernel is covered, so no grid or ghost copies.
fn glass_texel() -> vec2<f32> {
    let size = vec2<f32>(textureDimensions(source_texture)) * params.source_uv.zw;
    return params.source.zw / max(size, vec2<f32>(1.0));
}

fn glass_tap(pixel: vec2<f32>) -> vec4<f32> {
    let p = clamp(pixel, params.source.xy + vec2<f32>(0.5),
        params.source.xy + params.source.zw - vec2<f32>(0.5));
    return nullui_premultiply(source_at(p));
}

fn glass_downsample(uv: vec2<f32>) -> vec4<f32> {
    let pixel = global_pixel(uv);
    let t = glass_texel() * 0.5;
    let sum = glass_tap(pixel + vec2<f32>(-t.x, -t.y)) + glass_tap(pixel + vec2<f32>(t.x, -t.y))
        + glass_tap(pixel + vec2<f32>(-t.x, t.y)) + glass_tap(pixel + vec2<f32>(t.x, t.y));
    return nullui_unpremultiply(sum * 0.25);
}

fn glass_blur_axis(uv: vec2<f32>, source: vec4<f32>, axis: vec2<f32>) -> vec4<f32> {
    let step_px = dot(glass_texel(), axis);
    let sigma = nullui_param_f32(2u) / step_px;
    if sigma <= 0.05 { return source; }
    let pixel = global_pixel(uv);
    let reach = min(i32(ceil(sigma * 3.0)), 40);
    var color = glass_tap(pixel);
    var total = 1.0;
    for (var i = 1; i <= reach; i += 2) {
        let a = exp(-0.5 * f32(i * i) / (sigma * sigma));
        let b = exp(-0.5 * f32((i + 1) * (i + 1)) / (sigma * sigma));
        let w = a + b;
        if w < 0.0001 { break; }
        let offset = axis * (f32(i) + b / w) * step_px;
        color += (glass_tap(pixel + offset) + glass_tap(pixel - offset)) * w;
        total += 2.0 * w;
    }
    return nullui_unpremultiply(color / total);
}
