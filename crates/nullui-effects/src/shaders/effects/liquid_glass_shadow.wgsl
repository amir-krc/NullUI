// Drop shadow and outer hairline, painted on a layer larger than the pane.
fn nullui_effect(uv: vec2<f32>, source: vec4<f32>, backdrop: vec4<f32>) -> vec4<f32> {
    let pixel = global_pixel(uv);
    let margin = nullui_param_f32(0u);
    let unit = max(nullui_param_f32(3u), 0.001);
    let half_size = params.bounds.zw * 0.5 - vec2<f32>(margin);
    let local = pixel - params.bounds.xy - params.bounds.zw * 0.5;
    let radius = nullui_param_f32(1u);
    let smoothing = nullui_param_f32(2u);
    let d = glass_shape(local, half_size, radius, smoothing).x;
    if d <= -1.0 { return source; }
    let cast_d = glass_shape(local - vec2<f32>(0.0, 8.0 * unit), half_size, radius, smoothing).x;
    let shade = nullui_param_f32(4u) * (1.0 - smoothstep(-20.0 * unit, 26.0 * unit, cast_d));
    let line = 0.16 * (1.0 - smoothstep(0.4 * unit, 1.3 * unit, d));
    let keep = (1.0 - shade) * (1.0 - line);
    let dark = mix(1.0, keep, clamp(d + 0.5, 0.0, 1.0));
    let rgb = nullui_srgb_to_linear(glass_srgb(source.rgb) * dark);
    return vec4<f32>(rgb, source.a);
}

fn glass_srgb(c: vec3<f32>) -> vec3<f32> {
    let v = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
    return select(1.055 * pow(v, vec3<f32>(1.0 / 2.4)) - 0.055, v * 12.92, v <= vec3<f32>(0.0031308));
}
