---
name: nullui
description: Read before building an app or a component with the NullUI Rust UI library.
---

# Using NullUI

Working template: `crates/nullui-widgets/examples/starter.rs`.

## Model

- State lives in a struct implementing `Render`; `render` returns an `Element` tree.
- `cx.callback(|state| ..)` mutates and redraws. Attach it with
  `.on(handler.direct_listener(EventType::Click))`.
- `cx.listener(kind, ..)` gives the event itself and does **not** redraw; call
  `cx.notify()` when something visible changed.
- Run with `nullui_runtime::run_app(config, renderer, state, |_| {})`.

## Layout

- `Element::row`, `column`, `grid`, `container`, `text`.
- Flexbox: `gap`, `padding(sides(x, y))`, `grow`, `shrink`, `align_items`,
  `justify_content`, `size(Dimensions { .. })` with `length` or `percent`.
- `percent(1.0)` means 100%. Check that padded full-size containers do not
  overflow at a narrow window size.
- Give cards on wide windows a fixed or maximum width and center them.
- Keep clear of `cx.environment().safe_area_insets`.
- For right-to-left content use `direction_scope(WritingDirection::Rtl)`.

## Controls you build yourself

A pressable control needs all of these, as the starter's Save button shows:

- a stable `keyed(..)` name;
- `Interaction` with `FocusPolicy::TabStop`, a pointer cursor,
  `KeyboardActivation::EnterOrSpace` and `press_bounce_scale`;
- `Semantics::new(Role::..)`, with a label for icon-only controls;
- a height of at least 44 points.

## Widgets (`nullui-widgets`)

- Create once with `cx.new_entity`, place with `cx.entity(&w)`.
- Forward layout in `layout_changed` with `cx.layout_entity(&w, layout)`.
  Forgetting this breaks dragging.
- Listen with `cx.subscribe` (`SliderChanged`, `TabSelected`) and **store the
  returned `Subscription`**; dropping it stops the events.
- Register the glass shaders:
  `RendererConfig::default().effects(nullui_effects::registry()?)`.
- `Palette::default()` is a light palette. Pass your own for dark mode.

## Pitfalls

- Creating entities on every `render` resets their state.
- Text does not inherit a color; `TextStyle::default()` is white. Set it.
- Scroll containers need a bounded size. Use the virtual list for long lists.
- Liquid glass is invisible over a flat background; it needs content behind it.
- Honor `environment().reduced_motion` and `high_contrast`.
