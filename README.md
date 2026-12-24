<div align="center">

# NullUI

**A retained-mode UI engine in Rust, rendered with WGPU, with real liquid glass.**

![Liquid glass tab bar](docs/media/tab-bar.gif)

</div>

## Liquid glass

Glass that refracts what is behind it, bends light at the rim and moves on springs.

- **Materials:** regular, clear, dark and soft
- **Tab bar droplet:** the selection lifts into a magnifying lens, stretches while it travels and settles with a spring
- **Glass slider:** the thumb turns into a lens while dragged

![Materials on a desert backdrop](docs/media/materials-desert.png)
![Materials on white dunes](docs/media/materials-dunes.png)

| Slider on desert | Slider on dunes |
| --- | --- |
| ![Slider on desert](docs/media/slider-desert.gif) | ![Slider on dunes](docs/media/slider-dunes.gif) |

Full-rate recordings: [tab bar](docs/media/tab-bar.mp4), [slider, desert](docs/media/slider-desert.mp4), [slider, dunes](docs/media/slider-dunes.mp4).

```rust,ignore
use nullui_effects::{GlassAppearance, LiquidGlass};

// Register once: RendererConfig::default().effects(nullui_effects::registry()?)
LiquidGlass::regular().paint(&mut display_list, bounds, 24.0);
let pane = pane.backdrop_filter(LiquidGlass::clear().filter());
```

Enable the `liquid-glass` feature. See the [liquid glass notes](crates/nullui-effects/AGENTS.md).

## The engine

A native core for layout, text, input, accessibility, animation and rendering, targeting native windows and WebAssembly. Start with the [documentation index](docs/README.md).

## Status

NullUI is a work in progress.

- The glass tab bar and slider are available in Rust (`crates/nullui-widgets`, try `cargo run -p nullui-widgets --example glass`). The other widgets are still TypeScript (`packages/widgets`); removing TypeScript is the next goal.
- Parts of `docs/` still describe the upstream project.

## Credits

NullUI is inspired by and derived from **[Argui](https://github.com/ExtraBinoss/argui)** by ExtraBinoss and the Argui contributors. Thank you for the foundation.

The liquid glass work also builds on:

- [`@moerat/liquid-glass`](crates/nullui-effects/LICENSE-moerat-liquid-glass) (MIT, Glass HQ and unzoid)
- Kyant's lens design (Apache-2.0)
- liquid-rust (MIT / Apache-2.0)

We respect other people's work: original copyright and license notices are kept. See [NOTICE](NOTICE).

## License

MIT or Apache-2.0, at your option. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
