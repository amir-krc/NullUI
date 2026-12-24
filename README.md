<div align="center">

# NullUI

**Native UI in Rust, drawn by your own GPU pipeline, with real liquid glass.**

![Rust](https://img.shields.io/badge/Rust-2024_edition-b7410e)
![Renderer](https://img.shields.io/badge/renderer-WGPU-4c6ef5)
![License](https://img.shields.io/badge/license-MIT_OR_Apache--2.0-2f9e44)
![Status](https://img.shields.io/badge/status-early_preview-f08c00)

![Liquid glass tab bar](docs/media/tab-bar.gif)

[Highlights](#highlights) · [Quick start](#quick-start) · [NullUI vs Tauri](#nullui-vs-tauri) · [Status](#status) · [Docs](docs/README.md)

</div>

---

NullUI is a retained-mode UI engine. You describe the interface, the engine reconciles it with a persistent tree, recomputes only what changed and paints it with WGPU. No webview is needed to draw your app.

## Highlights

| | |
| --- | --- |
| **Liquid glass** | Refraction at the rim, frost, chromatic aberration, lens droplets |
| **Spring motion** | Interruptible springs for layout, transforms and paint |
| **Own renderer** | Damage tracking, compositor layers, custom effects and GPU canvases |
| **Layout and text** | Flex and grid, RTL, text editing and selection, virtualized lists |
| **Accessibility** | Semantic tree with AccessKit on native and a DOM adapter on the web |
| **Platform services** | Windows, tray, global shortcuts, file picker, clipboard, updater |
| **Targets** | Linux, macOS, Windows, WebAssembly; Android and iOS in preview |

## Liquid glass

![Materials on a desert backdrop](docs/media/materials-desert.png)
![Materials on white dunes](docs/media/materials-dunes.png)

| Slider on desert | Slider on dunes |
| --- | --- |
| ![Slider on desert](docs/media/slider-desert.gif) | ![Slider on dunes](docs/media/slider-dunes.gif) |

Full-rate recordings: [tab bar](docs/media/tab-bar.mp4), [slider, desert](docs/media/slider-desert.mp4), [slider, dunes](docs/media/slider-dunes.mp4).

## Quick start

You need a recent stable Rust toolchain (tested with 1.97). The crates are not on crates.io yet, so work from a clone:

```sh
git clone https://github.com/kakaxvpn-ctrl/NullUI.git
cd NullUI
cargo run -p nullui-widgets --example glass
cargo run -p nullui-widgets --example starter   # HIG-style starter screen
```

Glass on any element (enable the `liquid-glass` feature of `nullui-effects`):

```rust,ignore
use nullui_effects::LiquidGlass;

// Register the effects once.
let renderer = RendererConfig::default().effects(nullui_effects::registry()?);

// Then use them as backdrop filters.
let pane = pane.backdrop_filter(LiquidGlass::regular().blur(2.0).filter());
let lens = lens.backdrop_filter(LiquidGlass::lens().filter());
```

A glass tab bar in Rust:

```rust,ignore
use nullui_widgets::{TabBar, TabItem};

let tabs = cx.new_entity(TabBar::new("tabs", ["Home", "Search", "Music"].map(TabItem::new)));
// In render: cx.entity(&tabs). Subscribe to `TabSelected` for changes.
```

The complete wiring, including layout forwarding, is in [the example](crates/nullui-widgets/examples/glass.rs).

## How it works

```mermaid
flowchart LR
    App[Your app<br/>Rust] --> Runtime[nullui-runtime]
    Runtime --> UI[Retained tree<br/>layout and text]
    UI --> Paint[Paint commands]
    Paint --> GPU[nullui-render<br/>WGPU]
```

## NullUI vs Tauri

[Tauri](https://tauri.app/start/) is a mature framework that shows a web frontend in the operating system's webview, with Rust as the backend. NullUI takes the other road and draws every pixel itself.

| | **NullUI** | **Tauri 2** |
| --- | --- | --- |
| Rendering | Own WGPU renderer | System webview (WebView2, WKWebView, WebKitGTK, Android WebView) |
| UI language | Rust | Any HTML, CSS and JavaScript frontend |
| Look across platforms | One renderer everywhere | Depends on each system's webview version |
| Backdrop refraction | Built in as GPU effects | Limited by what each webview supports |
| Web ecosystem (CSS, npm UI kits) | Not available | Fully available |
| Desktop | Linux, macOS, Windows | Linux, macOS, Windows |
| Mobile | Preview; no iOS app shell yet | Android and iOS supported |
| Accessibility | AccessKit; still needs screen-reader validation | Inherited from the webview |
| Maturity | Early preview | Stable, large community and plugins |
| App size | Not measured yet | [Under 600 KB for a minimal app](https://tauri.app/start/), per its docs |

**Choose Tauri** if you have a web frontend or team, need mobile in production today, or depend on the web ecosystem.

**Choose NullUI** if you want a UI written in Rust, identical rendering across platforms, or GPU effects such as liquid glass, and can live with a young project.

<sub>Tauri details come from its [official docs](https://v2.tauri.app/reference/webview-versions/) as of December 2026. No performance benchmarks have been run, so none are claimed.</sub>

## Status

NullUI is an early preview. Expect breaking changes.

- [x] Liquid glass effects
- [x] Glass tab bar and slider in Rust (`crates/nullui-widgets`)
- [x] Remove the TypeScript layer
- [ ] Rebuild the other widgets, a gallery and Android packaging in Rust
- [ ] Publish crates
- [ ] Validate on Android and iOS devices

Some pages in `docs/` still describe the upstream project.

## Credits

NullUI is inspired by and derived from **[Argui](https://github.com/ExtraBinoss/argui)** by ExtraBinoss and the Argui contributors. Thank you for the foundation.

The liquid glass work also builds on:

- [`@moerat/liquid-glass`](crates/nullui-effects/LICENSE-moerat-liquid-glass) (MIT, Glass HQ and unzoid)
- Kyant's lens design (Apache-2.0)
- liquid-rust (MIT / Apache-2.0)

Original copyright and license notices are kept. See [NOTICE](NOTICE).

## License

MIT or Apache-2.0, at your option. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
