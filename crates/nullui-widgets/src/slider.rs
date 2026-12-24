use nullui_accessibility::{Role, SemanticValue, Semantics};
use nullui_core::{Key, KeyState, Point, Rect};
use nullui_effects::LiquidGlass;
use nullui_paint::{Border, Color, CornerRadii};
use nullui_runtime::{Context, EventEmitter, LayoutSnapshot, Render};
use nullui_ui::{
    AlignItems, CursorIcon, Dimensions, Element, EventType, FocusPolicy, Interaction,
    JustifyContent, LayoutTarget, PropertyKey, StyleTransition, TransitionRule, UiEvent,
    UiEventKind, length,
};

use crate::{Palette, pill, place};

/// Resting thumb diameter.
const THUMB: f32 = 16.0;
/// Width of the lifted glass thumb.
const LENS_WIDTH: f32 = 36.0;
/// Height of the lifted glass thumb and of the slider.
const LENS_HEIGHT: f32 = 24.0;

/// Emitted when the user changes the value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliderChanged(pub f32);

impl EventEmitter<SliderChanged> for Slider {}

/// A horizontal slider whose thumb turns into a glass lens while held.
pub struct Slider {
    key: String,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    width: f32,
    palette: Palette,
    bounds: Option<Rect>,
    held: bool,
    disabled: bool,
}

impl Slider {
    /// Creates a 240 wide slider from 0 to 100 in steps of 1.
    ///
    /// * `key` — identity unique in the window, used to find the slider in the layout.
    #[must_use]
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: 0.0,
            min: 0.0,
            max: 100.0,
            step: 1.0,
            width: 240.0,
            palette: Palette::default(),
            bounds: None,
            held: false,
            disabled: false,
        }
    }

    /// Sets the range from `min` to `max` in increments of `step`.
    ///
    /// A nonpositive or nonfinite `step` becomes 1; `max` is raised to at least `min`.
    #[must_use]
    pub fn range(mut self, min: f32, max: f32, step: f32) -> Self {
        self.min = min;
        self.max = max.max(min);
        self.step = if step.is_finite() && step > 0.0 {
            step
        } else {
            1.0
        };
        self.value = self.snap(self.value);
        self
    }

    /// Sets the logical `width`.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Sets whether the slider ignores pointer and key input.
    pub fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
        self.held = false;
    }

    /// Returns the current value.
    #[must_use]
    pub fn value(&self) -> f32 {
        self.value
    }

    /// Returns `value` moved onto the nearest step inside the range.
    fn snap(&self, value: f32) -> f32 {
        let steps = ((value - self.min) / self.step).round();
        (self.min + steps * self.step).min(self.max).max(self.min)
    }

    /// Sets the value and returns whether it changed.
    pub fn set(&mut self, value: f32) -> bool {
        let next = self.snap(value);
        let changed = next != self.value;
        self.value = next;
        changed
    }

    /// Sets the value and tells subscribers through `cx` when it changed.
    fn change(&mut self, value: f32, cx: &mut Context<Self>) {
        if self.set(value) {
            // A closed slider has no subscribers left to tell.
            let _ = cx.emit(SliderChanged(self.value));
        }
    }

    /// Returns the value under the window position `at`, once laid out.
    fn value_at(&self, at: Point) -> Option<f32> {
        let bounds = self.bounds?;
        let fraction = ((at.x - bounds.origin.x) / self.width).clamp(0.0, 1.0);
        Some(self.min + fraction * (self.max - self.min))
    }

    /// Handles one pointer or key `event`, recording effects in `cx`.
    fn handle(&mut self, event: &UiEvent, kind: EventType, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        match (&event.kind, kind) {
            (UiEventKind::Pointer(pointer), EventType::PointerDown) => {
                self.held = true;
                if let Some(value) = self.value_at(pointer.position) {
                    self.change(value, cx);
                }
            }
            (UiEventKind::Pointer(pointer), EventType::PointerMove) if self.held => {
                if let Some(value) = self.value_at(pointer.position) {
                    self.change(value, cx);
                }
            }
            (UiEventKind::Pointer(_), EventType::PointerUp | EventType::PointerCancel) => {
                self.held = false;
            }
            (UiEventKind::KeyInput(input), EventType::Key) if input.state == KeyState::Pressed => {
                let next = match input.key {
                    Key::ArrowLeft | Key::ArrowDown => self.value - self.step,
                    Key::ArrowRight | Key::ArrowUp => self.value + self.step,
                    Key::PageDown => self.value - self.step * 10.0,
                    Key::PageUp => self.value + self.step * 10.0,
                    Key::Home => self.min,
                    Key::End => self.max,
                    _ => return,
                };
                self.change(next, cx);
            }
            _ => return,
        }
        cx.notify();
    }

    /// Returns the thumb centred on `center`.
    fn thumb(&self, center: f32) -> Element {
        let (width, height) = if self.held {
            (LENS_WIDTH, LENS_HEIGHT)
        } else {
            (THUMB, THUMB)
        };
        let color = if self.held {
            Color::TRANSPARENT
        } else {
            self.palette.thumb
        };
        let spring = StyleTransition::new(nullui_ui::Transition::spring());
        let grow = |target| {
            TransitionRule::new(nullui_ui::Transition::spring())
                .property(PropertyKey::Layout(target))
        };
        let mut knob = pill(color, height / 2.0)
            .size(Dimensions {
                width: length(width),
                height: length(height),
            })
            .transition(
                spring
                    .rule(grow(LayoutTarget::WidthPx))
                    .rule(grow(LayoutTarget::HeightPx)),
            );
        if self.held {
            knob = knob.backdrop_filter(LiquidGlass::clear().filter());
        } else {
            knob = knob.border(Border::all(2.0, self.palette.accent));
        }
        place(
            Element::column([knob]),
            center - LENS_WIDTH / 2.0,
            0.0,
            LENS_WIDTH,
            LENS_HEIGHT,
        )
        .align_items(AlignItems::CENTER)
        .justify_content(JustifyContent::CENTER)
    }
}

impl Render for Slider {
    fn render(&mut self, cx: &mut Context<Self>) -> Element {
        let span = self.max - self.min;
        let fraction = if span > 0.0 {
            (self.value - self.min) / span
        } else {
            0.0
        };
        let filled = self.width * fraction;
        let center = THUMB / 2.0 + (self.width - THUMB) * fraction;
        let mut touch = place(Element::container([]), 0.0, 0.0, self.width, LENS_HEIGHT)
            .interaction(Interaction {
                focus_policy: FocusPolicy::TabStop,
                cursor: CursorIcon::Pointer,
                capture_on_press: true,
                ..Interaction::default()
            });
        for kind in [
            EventType::PointerDown,
            EventType::PointerMove,
            EventType::PointerUp,
            EventType::PointerCancel,
            EventType::Key,
        ] {
            touch = touch.on(cx.listener(kind, move |slider, event, cx| {
                slider.handle(event, kind, cx);
            }));
        }
        let value = SemanticValue::Number {
            value: f64::from(self.value),
            minimum: Some(f64::from(self.min)),
            maximum: Some(f64::from(self.max)),
            step: Some(f64::from(self.step)),
        };
        let track = |color| pill(color, 3.0).radius(CornerRadii::all(3.0));
        let mut root = Element::container([
            place(track(self.palette.track), 0.0, 9.0, self.width, 6.0),
            place(track(self.palette.accent), 0.0, 9.0, filled, 6.0),
            self.thumb(center),
            touch,
        ])
        .semantics(Semantics::new(Role::Slider).value(value))
        .size(Dimensions {
            width: length(self.width),
            height: length(LENS_HEIGHT),
        })
        .keyed(self.key.clone());
        if self.disabled {
            root = root.opacity(0.5);
        }
        root
    }

    fn layout_changed(&mut self, layout: &LayoutSnapshot, _cx: &mut Context<Self>) {
        if let Some(bounds) = layout.bounds(&self.key) {
            self.bounds = Some(bounds);
        }
    }
}
