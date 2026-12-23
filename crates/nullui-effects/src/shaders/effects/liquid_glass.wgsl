// Liquid glass face: edge refraction, dispersion, tone, tint and overhead light.
//
// The inward rim pull, light/dark tone range and rim-light layout follow
// @moerat/liquid-glass 0.1.0 (MIT, (c) 2026 Glass HQ, (c) 2026 unzoid).
// See ../../../LICENSE-moerat-liquid-glass.

fn glass_sample(pixel: vec2<f32>) -> vec4<f32> {
    let p = clamp(pixel, params.source.xy + vec2<f32>(0.5),
        params.source.xy + params.source.zw - vec2<f32>(0.5));
    return source_at(p);
}

fn glass_encode(c: vec3<f32>) -> vec3<f32> {
    let v = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
    return select(1.055 * pow(v, vec3<f32>(1.0 / 2.4)) - 0.055, v * 12.92, v <= vec3<f32>(0.0031308));
}

// Mean sRGB luma behind the whole pane, so `auto` flips the face as one piece.
fn glass_backdrop_luma() -> f32 {
    var sum = 0.0;
    for (var y = 0; y < 4; y += 1) {
        for (var x = 0; x < 4; x += 1) {
            let at = (vec2<f32>(f32(x), f32(y)) + 0.5) * 0.25;
            let c = glass_encode(glass_sample(params.bounds.xy + at * params.bounds.zw).rgb);
            sum += dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
        }
    }
    return sum / 16.0;
}

fn nullui_effect(uv: vec2<f32>, source: vec4<f32>, backdrop: vec4<f32>) -> vec4<f32> {
    let pixel = global_pixel(uv);
    let half_size = params.bounds.zw * 0.5;
    let local = pixel - params.bounds.xy - half_size;
    let corner = select(
        select(params.radii.x, params.radii.y, local.x > 0.0),
        select(params.radii.w, params.radii.z, local.x > 0.0), local.y > 0.0);
    let radius = max(corner, 0.0);
    let unit = max(nullui_param_f32(13u), 0.001);
    let field = glass_shape(local, half_size, radius, nullui_param_f32(15u));
    let within = max(-field.x, 0.0);
    var normal = field.yz;
    if nullui_param_bool(8u) {
        normal = normalize(normal + local / max(length(local), 0.0001));
    }

    // Refraction: what is behind is pulled inward near the rim.
    let band = min(nullui_param_f32(4u), min(half_size.x, half_size.y));
    var pull = 0.0;
    if band > 0.0 && within < band {
        // Small panes bend less, so their content never folds over itself.
        let most = min(max(min(radius, min(half_size.x, half_size.y)), 1.0) * 0.33, band * 0.45);
        pull = min(nullui_param_f32(0u), most) * pow(1.0 - within / band, 2.5);
    }
    let zoom = max(nullui_param_f32(17u), 0.01);
    // A magnifying droplet bends only around its two round ends, so whatever
    // sits above or below its middle stays straight and readable.
    if zoom > 1.0 {
        let along = select(abs(local.y) - (half_size.y - radius),
            abs(local.x) - (half_size.x - radius), half_size.x >= half_size.y);
        pull *= smoothstep(0.1, 1.0, along / max(radius, 1.0));
    }
    let shift = -normal * pull - local * (1.0 - 1.0 / zoom);
    var color = glass_sample(pixel + shift);
    let spread = nullui_param_f32(1u) * 0.22;
    if spread > 0.0 && pull > 0.0 {
        color.r = glass_sample(pixel + shift * (1.0 - spread)).r;
        color.b = glass_sample(pixel + shift * (1.0 + spread)).b;
    }

    // Color work happens in sRGB space, as on Apple platforms.
    var rgb = glass_encode(color.rgb);
    let luma = dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
    let chroma = max(max(rgb.r, rgb.g), rgb.b) - min(min(rgb.r, rgb.g), rgb.b);
    let strength = nullui_param_f32(14u);
    let soften = 0.38 * strength * smoothstep(0.12, 0.72, chroma);
    let saturation = nullui_param_f32(5u) * (1.0 - soften);
    let appearance = nullui_param_i32(16u);
    var dark = f32(appearance == 1);
    if appearance == 2 { dark = 1.0 - smoothstep(0.34, 0.48, glass_backdrop_luma()); }
    // Flat black and white map to 128/253 in light and 20/132 in dark appearance.
    let low = mix(0.502, 0.078, dark);
    let high = mix(0.992, 0.518, dark);
    let toned = mix(luma, low + (high - low) * luma, strength);
    rgb = vec3<f32>(toned) + (rgb - vec3<f32>(luma)) * saturation;
    rgb = (rgb - vec3<f32>(0.5)) * nullui_param_f32(7u) + vec3<f32>(0.5 + nullui_param_f32(6u));
    let tint = glass_encode(vec3<f32>(nullui_param_f32(9u), nullui_param_f32(10u), nullui_param_f32(11u)));
    rgb = clamp(mix(rgb, tint, nullui_param_f32(12u)), vec3<f32>(0.0), vec3<f32>(1.0));

    // Light from above: a hairline on the rim and a soft glow fading inward.
    let light = nullui_param_f32(3u);
    let facing = abs(normal.y);
    let shine = facing * facing * facing;
    let inward = 1.0 - clamp(within / (11.0 * unit), 0.0, 1.0);
    let glow = (0.25 + 0.75 * shine) * inward * inward;
    let line = (0.35 + 0.65 * shine) * (1.0 - smoothstep(0.35 * unit, 1.0 * unit, within));
    let edge = (0.35 + 0.65 * (1.0 - facing)) * (1.0 - smoothstep(0.0, 10.0 * unit, within));
    rgb *= 1.0 - 0.07 * light * edge;
    rgb += (vec3<f32>(1.0) - rgb) * light * clamp(0.2 * glow + 0.55 * line, 0.0, 1.0);
    return vec4<f32>(nullui_srgb_to_linear(rgb), color.a);
}
