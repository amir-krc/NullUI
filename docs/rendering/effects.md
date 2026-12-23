# GPU effects

`nullui-render` validates effect definitions and executes their passes.
`nullui-effects` provides optional presets. Applications register only the
definitions they use.

```toml
[dependencies]
nullui-effects = { version = "0.4.0", features = ["artistic"] }
```

```rust,ignore
let renderer = nullui_render::RendererConfig::default()
    .effects(nullui_effects::registry()?);
```

Using an unregistered effect is a rendering error. Registration is explicit and
local to `RendererConfig`; there is no global registry.

## Element composition

- `filter` processes an element's rendered content.
- `backdrop_filter` processes the scene behind the element.
- `mask` sets the layer alpha mask.
- `opacity` sets group opacity.
- `clip` applies the element's rounded geometric clip without creating an
  offscreen layer by itself.
- `layer` replaces the complete layer configuration.

The renderer creates offscreen passes only when layer analysis requires them.
Filters do not change layout.

## Custom definition

An effect has a stable namespaced ID, typed parameter schema, and one or more
fragment passes:

```rust,ignore
use nullui_paint::EffectId;
use nullui_render::{
    EffectDamage, EffectDefinition, EffectParameter, EffectParameterType,
    EffectPassDefinition, EffectRegistry,
};

const TINT: EffectId = EffectId::new("acme.color.tint");

let tint = EffectDefinition::new(
    TINT,
    &[EffectParameter::new("amount", EffectParameterType::F32)],
    &[EffectPassDefinition::fragment("tint", r#"
fn nullui_effect(
    _uv: vec2<f32>,
    source: vec4<f32>,
    _backdrop: vec4<f32>,
) -> vec4<f32> {
    let amount = nullui_param_f32(0u);
    let tint = nullui_srgb_to_linear(vec3<f32>(1.0, 0.2, 0.1));
    return mix(source, vec4<f32>(tint, source.a), amount);
}
"#)],
)
.damage(EffectDamage::Bounded);

let registry = EffectRegistry::new([tint])?;
```

The registry rejects invalid WGSL, duplicate IDs or parameter names, empty
names, and invalid pass divisors. Instances provide exact names and types:

```rust,ignore
use nullui_paint::{EffectInstance, EffectValue, Filter};

let filter = Filter::Effect(EffectInstance::new(
    TINT,
    [("amount", EffectValue::F32(0.35))],
));
```

Parameters support scalars, booleans, vectors, matrices, colors, and logical
pixels. The adapter packs them into bounded storage; custom definitions never
receive raw WGPU handles.

Custom effects are damage-safe by default: `EffectDamage::Unbounded` makes any
scene change choose a full effect composition. Declare `Bounded` only when all
passes keep their texture reads inside the layer allocation. The renderer then
gets the output rectangle from the laid-out `LayerStyle`, expands backdrop
dependencies by each filter's sampling radius, and repaints the complete effect
output only when those regions intersect. For a shader with a dynamic sampling
radius, attach the conservative logical-pixel distance to its instance with
`EffectInstance::expansion`; DPI scaling and physical clipping remain automatic.

The scroll edge-fade and edge-shadow presets are bounded: their shader samples
only the scroll viewport layer. Changes in scroll position update the effect
parameters and damage that viewport, rather than forcing a full-window effect
composition. Register the preset definitions in the application's renderer with
`RendererConfig::effects(nullui_effects::registry()?)` when using them.

`source`, `backdrop`, sampling helpers, and color parameters use straight
alpha extended linear sRGB. The generated ABI unpremultiplies layer textures
before custom code and premultiplies the result afterward. Use
`nullui_srgb_to_linear` for shader literals authored in sRGB.

Passes can request downsampling. `EffectQuality::{Normal, Balanced, Performance,
Custom}` lets the application combine that request with a global quality choice.

## Liquid glass

Enable the dedicated preset:

```toml
nullui-effects = { version = "0.4.0", features = ["liquid-glass"] }
```

```rust,ignore
use nullui_effects::{GlassAppearance, LiquidGlass};

// Complete pane in a display list: shadow, hairline, squircle and glass.
LiquidGlass::regular().paint(&mut display_list, bounds, 24.0);

// Material only, on an element that supplies its own shape.
let pane = pane.backdrop_filter(LiquidGlass::clear().filter());

let night = LiquidGlass::regular().appearance(GlassAppearance::Dark);
```

`regular` is frosted and tones the backdrop to a light or dark face; `Auto`
chooses from the mean brightness behind the pane. `clear` keeps the backdrop
sharp and only bends and lights the rim. The frost downsamples to quarter
resolution before a dense Gaussian. Elements and `paint` both get the drop
shadow, outer hairline and continuous corners. In TSX use
`backdropFilter="liquid-glass(regular|clear [light|dark] [8px])"`, and
`<Slider glass />` for a lens thumb. Logical lengths scale with DPI.

The shape distance follows liquid-rust (MIT/Apache-2.0). Rim refraction, tone
range and lighting follow `@moerat/liquid-glass` (MIT), recorded in
`crates/nullui-effects/LICENSE-moerat-liquid-glass`.

## Profiling

With renderer profiling enabled, every pass records a timestamp named
`effect.<effect-id>.<pass-name>` plus duration, processed pixels, and render
object identity. This keeps custom effects visible in DevTools traces.

The Widget Gallery's **Effects** pages exercise presets, live parameters,
scrolling content, and fallback behavior.
