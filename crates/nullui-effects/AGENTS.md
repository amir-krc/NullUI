# Liquid glass: guide for AI coders

Read the root `AGENTS.md` first. Its rules (600-line files, tests in `tests/`,
Rustdoc on every function) apply here.

## Use it

```rust,ignore
use nullui_effects::{GlassAppearance, LiquidGlass};

// Register once: RendererConfig::default().effects(nullui_effects::registry()?)
LiquidGlass::regular().paint(&mut display_list, bounds, 24.0); // full pane
let pane = pane.backdrop_filter(LiquidGlass::clear().filter()); // face only
```

From TSX, or any element's `backdropFilter`, the pane is complete:
`backdropFilter="liquid-glass(regular)"`, `liquid-glass(clear)`,
`liquid-glass(dark 8px)`. Set corner radius on the element.
`<Slider glass />` turns the thumb into a lens while dragged.

Feature flag: `liquid-glass`. Lengths are logical pixels.

## Map

Outside this crate: `nullui-paint/src/glass.rs` (effect IDs, shadow layer and
mask), `nullui-layout/src/paint.rs` (applies them to elements) and
`nullui-schema/src/backdrop_filter.rs` (`liquid-glass()` parsing).

| File (under `src/`) | Role |
|---|---|
| `liquid_glass.rs` | Public builder, clamping, `paint` |
| `liquid_glass/passes.rs` | Parameter order and render passes |
| `shaders/effects/liquid_glass_shape.wgsl` | Squircle distance and normal |
| `shaders/effects/liquid_glass_blur.wgsl` | Half, quarter, blur X, blur Y |
| `shaders/effects/liquid_glass.wgsl` | Refraction, color, light |
| `shaders/effects/liquid_glass_shadow.wgsl` | Drop shadow and hairline |

## Rules that are easy to break

- Parameter order in `passes.rs` fixes the shader indices. `tint` takes four
  words. Append new parameters at the end, then update the WGSL and tests.
- The squircle formula exists twice: in the shape shader and in
  `nullui-render/src/shaders/effects/compositor.wgsl`. Change both together.
- A pass can only read the previous pass's output, not the sharp backdrop.
- Blur must cover every texel. Sparse taps cause grid and ghost artifacts.
- Do color math in sRGB space and return linear.
- `filter()` picks the clear effect when `blur` is zero.

## Check

```sh
cargo test -p nullui-effects --all-features
```

Tests do not judge looks. Render a pane offscreen
(`SurfaceRenderer::new_offscreen`) over text and saturated shapes at scale 3,
and inspect the image before and after a shader change.

## Credits

Keep the license files and shader headers: Kyant (Apache-2.0, earlier lens design),
`@moerat/liquid-glass` (MIT), liquid-rust (MIT/Apache-2.0).

## Tab bar droplet

- `LiquidGlass::lens()` / `liquid-glass(lens)`: clear magnifying centre, refracting ring.
- `transitionLiquid="left" | "right"` (nullui-schema `builtin/transition.rs`): springs on
  layout insets; the named edge leads so the element stretches while travelling.
- `TabBar glass` (`packages/widgets/src/{react,solid}/tab-bar.tsx`, geometry in
  `shared/tab-bar.ts`). Keep both hosts in step.
- A spring retargeted every frame must keep its clock (`Motion::spring_to`); there is a
  regression test in `crates/nullui-animation/tests/controller.rs`.
