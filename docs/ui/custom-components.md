# Custom components and state

NullUI's TSX primitives are lowercase: `rectangle` paints a surface,
`row` and `column` arrange children, and `text` draws content. A custom
component is an ordinary Solid or React function that returns those primitives.
The adapter sends the resulting tree to the Rust host, which owns layout,
painting, input, and retained element identity. You do not need to add a Rust
primitive for every reusable card or application component.

## Compose a card from primitives

This Solid component accepts data through props. Two instances reuse the same
tree structure with different values:

The live Solid example below runs on the Rust WebAssembly host. Each card is
one custom component, and each nested primitive becomes a retained native
element.

<!-- nullui-example:custom-elements -->

`rectangle` supplies paint, radius, and padding. `column` stacks the label
and value; `row` places the dot beside the label. `text` needs an explicit
color because raw text does not automatically inherit widget theme tokens.
The `id` prop is an optional native identity for references and tests; when
mapping a changing list in Solid or React, also give each component a stable
framework `key`.

In Rust, the corresponding surface is an `Element::container` or any layout
element with paint applied. There is no separate `Element::rectangle`
constructor:

```rust
use nullui_ui::{Color, Element, length};

fn metric_card(label: &str, value: &str) -> Element {
    Element::container([
        Element::column([
            Element::row([Element::text(label)]).gap(8.0),
            Element::text(value),
        ])
        .gap(10.0),
    ])
    .width(length(220.0))
    .background(Color::WHITE)
}
```

## Add state with a separate counter

Keep state in the framework component. An NullUI `Button` handles native
pointer, keyboard, focus, and accessibility behavior; its callback updates the
signal. Solid then sends only the changed text to the retained host:

This is a second, independent WebAssembly example. Click **Increment** and
watch the count change without remounting the scene.

<!-- nullui-example:counter -->

React uses the same primitives and native host; its state setter uses the
functional form:

For sizing and flex behavior, read [layout](layout.md). For paint and clipping,
read [styling](styling.md). For widget theme tokens and interactive controls,
read [theme](theme.md) and [controls](controls.md). The Solid and React host
contract explains reconciliation and native IDs.
The browser examples require WebGPU; the same components also run in the
desktop gallery.
