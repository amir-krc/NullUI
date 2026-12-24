# Building apps with NullUI (guide for AI coding agents)

NullUI is a retained-mode UI library written entirely in Rust and rendered with
WGPU. Your job with it: write a **Rust** app for your user that looks and feels
like it follows Apple's Human Interface Guidelines (HIG). There is no HTML, CSS,
JSX or TypeScript layer.

Changing NullUI itself instead? Read
[docs/contributing/agent-rules.md](docs/contributing/agent-rules.md).

## Read in this order

1. This file.
2. [`crates/nullui-widgets/examples/starter.rs`](crates/nullui-widgets/examples/starter.rs):
   a complete screen that compiles. **Copy it and edit it** instead of writing
   from memory.
3. [`skills/nullui/SKILL.md`](skills/nullui/SKILL.md): API patterns and pitfalls.
4. [`skills/nullui/references/hig-design.md`](skills/nullui/references/hig-design.md):
   design values and the checklist to pass before delivering.

## Setup

The crates are not on crates.io yet, so depend on the repository:

```toml
[dependencies]
nullui-accessibility = { git = "https://github.com/kakaxvpn-ctrl/NullUI" }
nullui-core = { git = "https://github.com/kakaxvpn-ctrl/NullUI" }
nullui-effects = { git = "https://github.com/kakaxvpn-ctrl/NullUI", features = ["liquid-glass"] }
nullui-paint = { git = "https://github.com/kakaxvpn-ctrl/NullUI" }
nullui-platform = { git = "https://github.com/kakaxvpn-ctrl/NullUI" }
nullui-render = { git = "https://github.com/kakaxvpn-ctrl/NullUI" }
nullui-runtime = { git = "https://github.com/kakaxvpn-ctrl/NullUI" }
nullui-text = { git = "https://github.com/kakaxvpn-ctrl/NullUI" }
nullui-ui = { git = "https://github.com/kakaxvpn-ctrl/NullUI" }
nullui-widgets = { git = "https://github.com/kakaxvpn-ctrl/NullUI" }
```

Rust edition 2024. Try the demos from a clone:

```sh
cargo run -p nullui-widgets --example starter
cargo run -p nullui-widgets --example glass
```

## Rules

- Never invent an API. Check the source in `crates/` or `cargo doc`.
- Ready-made widgets are only `Slider` and `TabBar`. Build buttons, cards, rows
  and toggles from `Element`, with interaction **and** semantics.
- Define semantic colors once for light and dark; no scattered literals.
- Deliver only after `cargo clippy` is clean and you have looked at a screenshot
  in light and dark. If you could not, tell your user.
