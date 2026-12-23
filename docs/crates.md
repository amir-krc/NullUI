# Crates, dependencies, and features

For a Rust application in NullUI 0.4, start with `nullui-runtime`. The
[`nullui init rust`](cli.md#create-an-application) scaffold creates a
`Cargo.toml` pinned to its own CLI version and imports its public runtime
types. There is no single `nullui` umbrella crate in this workspace. A Solid
or React TSX application should use the CLI-generated packages and host;
it does not need to list engine crates manually.

## Choose the dependency you need

| Need | Direct dependency | When to add it |
| --- | --- | --- |
| A native Rust application | `nullui-runtime` | Start here; it composes windows, models, input, layout, and rendering. |
| Native file selection or platform APIs | `nullui-platform` | Use its API directly; enable `file-picker` for dialogs. |
| Fluent translations and locale negotiation | `nullui-i18n` | Add when the app has translated messages. |
| Signed application updates | `nullui-updater` | Add only when shipping an updater. |
| Custom WGSL effects | `nullui-effects` | Add for effect definitions used by the renderer. |
| Lower-level engine integration | `nullui-ui`, `nullui-layout`, `nullui-paint`, `nullui-render`, `nullui-text` | Add only if the app actually imports those APIs. |
| Transaction host or custom adapter | `nullui-host`, `nullui-schema` | For host and adapter authors; ordinary apps use the runtime or CLI. |

`nullui-core`, `nullui-animation`, `nullui-theme`, `nullui-accessibility`,
`nullui-media`, and `nullui-inspect` are focused layers. Add one directly only
when using its public types. Cargo resolves the runtime's internal
dependencies for you; copying the whole workspace into an app's manifest is
unnecessary. The [repository structure](repo/structure.md#crates) guide lists
every crate and its dependency direction.

## Add runtime features

The generated Rust manifest is equivalent to:

```toml
[dependencies]
nullui-runtime = "=0.4.0"
```

Add only the capabilities the app uses:

```toml
[dependencies]
nullui-runtime = { version = "=0.4.0", features = ["tasks", "tray"] }
nullui-platform = { version = "=0.4.0", features = ["file-picker"] }
nullui-i18n = "=0.4.0"
```

These Cargo commands add the same exact version requirements:

```sh
cargo add nullui-runtime@=0.4.0 --features tasks,tray
cargo add nullui-platform@=0.4.0 --features file-picker
cargo add nullui-i18n@=0.4.0
nullui check
```

`cargo add` changes dependencies; `nullui check` validates the application.
For a generated Rust app, `nullui init rust --feature tasks` also enables
runtime tasks at creation. For TSX apps, `nullui init solid --feature tasks`
wires the matching native host feature. The CLI's `--feature` choices at init
are `tasks` and, for native TSX, `automation`; this is separate from the
full Cargo feature set below.

| `nullui-runtime` feature | Adds | Typical use |
| --- | --- | --- |
| `tasks` | Async task scheduling | Background work attached to app models. |
| `inspect` | `nullui-inspect` records | Custom inspection or tooling. |
| `media` | Host media transaction support | Media-backed host content. |
| `tray` | `nullui-platform/tray` | System tray integration. |
| `global-shortcuts` | `nullui-platform/global-shortcuts` | OS-level key bindings. |
| `native-popups` | `nullui-platform/native-popups` | Popups beyond the app window where supported. |
| `desktop-backdrop` | `nullui-platform/desktop-backdrop` | Acrylic, Mica, or native backdrop effects. |
| `window-input-regions` | `nullui-platform/window-input-regions` | Pointer holes and custom hit regions. |
| `webview` | WebView and its native host dependencies | Embedded Web content on supported desktops. |
| `android`, `ios` | Runtime entry hooks | Native mobile shells supplied by the app. |

The runtime defaults to no optional features. Desktop and Web rendering
backends are chosen by the Cargo target, not by a `web` or `desktop` feature.
Platform support is still target-specific: for example, the WebView path
brings GTK dependencies on Linux, and native popup behavior depends on the
window backend. Read [desktop windows](platform/desktop.md) and
[native mobile](native-mobile.md) before enabling those integrations.

Some capabilities live in their own crates rather than a runtime feature:

| Capability | Dependency or feature |
| --- | --- |
| File picker | `nullui-platform` with `file-picker`. |
| Localization | `nullui-i18n`. |
| Signed updater | `nullui-updater`. |
| WGSL effects | `nullui-effects` with only its required effect features. |
| Native test driver | The CLI's `--feature automation` for generated native TSX apps, or `nullui-automation` for a custom harness. |

`nullui-effects` offers `blur`, `shadow`, `color`, `refraction`, `liquid-glass`,
`artistic`, and `scroll`. For example, an app using only blur can add
`nullui-effects = { version = "=0.4.0", features = ["blur"] }`. Avoid enabling
all effects just to use one shader.

To see the actual resolved graph in a Rust project, use
`cargo tree -e features` or `cargo tree -e features -i nullui-runtime`. These are Cargo
dependency diagnostics; use `nullui check` for the NullUI application itself.
The root [Cargo manifest](../Cargo.toml) owns the current versions and the
minimum Rust version for source builds.
