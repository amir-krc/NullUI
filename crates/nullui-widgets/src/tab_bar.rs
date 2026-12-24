use std::time::Duration;

use nullui_accessibility::{Role, SemanticState, Semantics};
use nullui_animation::Frame;
use nullui_core::{Key, KeyState, Point, Rect};
use nullui_effects::LiquidGlass;
use nullui_paint::{Color, CornerRadii};
use nullui_runtime::{Context, EventEmitter, LayoutSnapshot, Render};
use nullui_text::TextStyle;
use nullui_ui::{
    AlignItems, CursorIcon, Dimensions, Element, EventType, FocusPolicy, Interaction,
    JustifyContent, LengthPercentageAuto, Position, Sides, StyleTransition, UiEvent, UiEventKind,
    UserSelect, length, percent,
};

use crate::{Palette, pill, place};

/// Gap between the bar edge and the resting selection pill.
const INSET: f32 = 4.0;
/// How long the droplet stays lifted after release, while its spring travels.
const SETTLE: Duration = Duration::from_millis(380);
/// How long the lens stays clear while the droplet lands back into its slot.
const LAND: Duration = Duration::from_millis(320);

/// Emitted when the user picks another destination.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TabSelected(pub usize);

impl EventEmitter<TabSelected> for TabBar {}

/// One destination of a tab bar.
#[derive(Clone, Debug)]
pub struct TabItem {
    label: String,
    icon: Option<Element>,
    active_icon: Option<Element>,
    disabled: bool,
}

impl TabItem {
    /// Creates an enabled destination named `label`, without an icon.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            active_icon: None,
            disabled: false,
        }
    }

    /// Draws `icon` above the label.
    #[must_use]
    pub fn icon(mut self, icon: Element) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Draws `icon` instead of the resting one while this destination is highlighted.
    #[must_use]
    pub fn active_icon(mut self, icon: Element) -> Self {
        self.active_icon = Some(icon);
        self
    }

    /// Sets whether the destination refuses selection.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A navigation bar whose glass selection droplet follows taps, drags and arrow keys.
pub struct TabBar {
    key: String,
    items: Vec<TabItem>,
    selected: usize,
    width: f32,
    height: f32,
    palette: Palette,
    bounds: Option<Rect>,
    drag: Option<f32>,
    pressed: bool,
    settle: Duration,
    land: Duration,
    left: f32,
    leads_right: bool,
}

impl TabBar {
    /// Creates a 328 by 64 bar.
    ///
    /// * `key` — identity unique in the window, used to find the bar in the layout.
    /// * `items` — the destinations, from left to right. The first enabled one starts selected.
    #[must_use]
    pub fn new(key: impl Into<String>, items: impl IntoIterator<Item = TabItem>) -> Self {
        let items: Vec<TabItem> = items.into_iter().collect();
        let selected = items.iter().position(|item| !item.disabled).unwrap_or(0);
        let mut bar = Self {
            key: key.into(),
            items,
            selected,
            width: 328.0,
            height: 64.0,
            palette: Palette::default(),
            bounds: None,
            drag: None,
            pressed: false,
            settle: Duration::ZERO,
            land: Duration::ZERO,
            left: INSET,
            leads_right: true,
        };
        bar.left = bar.droplet().0;
        bar
    }

    /// Sets the logical `width` and `height` of the bar.
    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self.left = self.droplet().0;
        self
    }

    /// Sets the bar colors to `palette`.
    #[must_use]
    pub fn palette(mut self, palette: Palette) -> Self {
        self.palette = palette;
        self
    }

    /// Returns the index of the selected destination.
    #[must_use]
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// Returns the width of one destination.
    fn slot(&self) -> f32 {
        (self.width - INSET * 2.0) / self.items.len().max(1) as f32
    }

    /// Returns the enabled destination whose slot centre is closest to the bar-local `x`,
    /// or `None` when every destination is disabled.
    #[must_use]
    pub fn index_at(&self, x: f32) -> Option<usize> {
        let slot = self.slot();
        let away = |index: usize| (INSET + slot * (index as f32 + 0.5) - x).abs();
        (0..self.items.len())
            .filter(|&index| !self.items[index].disabled)
            .min_by(|&a, &b| away(a).total_cmp(&away(b)))
    }

    /// Returns whether the droplet is held or still travelling.
    fn lifted(&self) -> bool {
        self.pressed || !self.settle.is_zero()
    }

    /// Returns whether the droplet is drawn as a clear lens.
    fn lens(&self) -> bool {
        self.lifted() || !self.land.is_zero()
    }

    /// Returns the droplet insets as `(left, right, top)`; bottom equals top.
    #[must_use]
    pub fn droplet(&self) -> (f32, f32, f32) {
        let slot = self.slot();
        let half = slot / 2.0;
        let low = INSET + half;
        let center = self.drag.map_or(low + slot * self.selected as f32, |x| {
            x.min(self.width - low).max(low)
        });
        let (grow, edge) = if self.lifted() {
            (10.0, -7.0)
        } else {
            (0.0, INSET)
        };
        (
            center - half - grow,
            self.width - center - half - grow,
            edge,
        )
    }

    /// Makes the edge facing the direction of travel the stiffer one.
    fn aim(&mut self) {
        let left = self.droplet().0;
        if (left - self.left).abs() > 0.5 {
            self.leads_right = left > self.left;
            self.left = left;
        }
    }

    /// Selects `index` and returns whether the selection changed.
    pub fn select(&mut self, index: usize) -> bool {
        let enabled = self.items.get(index).is_some_and(|item| !item.disabled);
        if !enabled || index == self.selected {
            return false;
        }
        self.selected = index;
        self.aim();
        true
    }

    /// Selects `index` and tells subscribers through `cx` when it changed.
    fn choose(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.select(index) {
            // A closed bar has no subscribers left to tell.
            let _ = cx.emit(TabSelected(index));
        }
    }

    /// Records where the bar sits in the window, as `layout_changed` does.
    pub fn set_bounds(&mut self, bounds: Rect) {
        self.bounds = Some(bounds);
    }

    /// Lifts the droplet under the window position `at`.
    pub fn press(&mut self, at: Point) {
        let Some(bounds) = self.bounds else { return };
        self.pressed = true;
        self.drag = Some(at.x - bounds.origin.x);
        self.aim();
    }

    /// Moves a held droplet to the window position `at`.
    pub fn drag_to(&mut self, at: Point) {
        if self.pressed {
            self.press(at);
        }
    }

    /// Lets go of the droplet and returns the slot it was over, if it was held.
    pub fn release(&mut self) -> Option<usize> {
        if !self.pressed {
            return None;
        }
        let target = self.drag.take().and_then(|x| self.index_at(x));
        self.pressed = false;
        self.settle = SETTLE;
        self.land = LAND;
        self.aim();
        target
    }

    /// Advances the landing timers by `elapsed`.
    pub fn advance(&mut self, elapsed: Duration) {
        if self.pressed {
            return;
        }
        if self.settle.is_zero() {
            self.land = self.land.saturating_sub(elapsed);
        } else {
            self.settle = self.settle.saturating_sub(elapsed);
            self.aim();
        }
    }

    /// Handles one pointer or key `event`, recording effects in `cx`.
    fn handle(&mut self, event: &UiEvent, kind: EventType, cx: &mut Context<Self>) {
        match (&event.kind, kind) {
            (UiEventKind::Pointer(pointer), EventType::PointerDown) => self.press(pointer.position),
            (UiEventKind::Pointer(pointer), EventType::PointerMove) if self.pressed => {
                self.drag_to(pointer.position);
            }
            (UiEventKind::Pointer(_), EventType::PointerUp) => {
                if let Some(index) = self.release() {
                    self.choose(index, cx);
                }
            }
            (UiEventKind::Pointer(_), EventType::PointerCancel) => {
                self.release();
            }
            (UiEventKind::KeyInput(input), EventType::Key) if input.state == KeyState::Pressed => {
                let enabled = |index: &usize| !self.items[*index].disabled;
                let (after, before) = (self.selected + 1..self.items.len(), 0..self.selected);
                let next = match input.key {
                    Key::ArrowLeft => before.rev().find(enabled),
                    Key::ArrowRight => after.clone().find(enabled),
                    Key::Home => (0..self.items.len()).find(enabled),
                    Key::End => (0..self.items.len()).rev().find(enabled),
                    _ => return,
                };
                let Some(next) = next else { return };
                self.choose(next, cx);
            }
            _ => return,
        }
        cx.notify();
        if self.settle > Duration::ZERO || self.land > Duration::ZERO {
            cx.request_animation_frame();
        }
    }

    /// Returns the label row, highlighting `highlighted`.
    fn labels_row(&self, highlighted: usize) -> Element {
        let items = self.items.iter().enumerate().map(|(index, item)| {
            let color = if index == highlighted {
                self.palette.text_accent
            } else {
                self.palette.text
            };
            let text = Element::text(item.label.clone())
                .text_style(TextStyle {
                    font_size: 13.0,
                    line_height: 18.0,
                    weight: 600,
                    color,
                    ..TextStyle::default()
                })
                .user_select(UserSelect::None);
            let tab = Semantics::new(Role::Tab)
                .label(item.label.clone())
                .state(SemanticState {
                    selected: index == self.selected,
                    disabled: item.disabled,
                    ..SemanticState::default()
                });
            let icon = if index == highlighted {
                item.active_icon.as_ref().or(item.icon.as_ref())
            } else {
                item.icon.as_ref()
            };
            let mut cell = Element::column(icon.cloned().into_iter().chain([text]))
                .gap(2.0)
                .semantics(tab)
                .align_items(AlignItems::CENTER)
                .justify_content(JustifyContent::CENTER);
            if item.disabled {
                cell = cell.opacity(0.5);
            }
            cell = cell.size(Dimensions {
                width: length(self.slot()),
                height: percent(1.0),
            });
            cell
        });
        place(
            Element::row(items),
            INSET,
            0.0,
            self.width - INSET * 2.0,
            self.height,
        )
    }

    /// Returns the droplet layer drawn with `element`'s paint.
    fn droplet_layer(&self, element: Element) -> Element {
        let (left, right, edge) = self.droplet();
        element
            .position(Position::Absolute)
            .absolute(Sides {
                left: LengthPercentageAuto::length(left),
                right: LengthPercentageAuto::length(right),
                top: LengthPercentageAuto::length(edge),
                bottom: LengthPercentageAuto::length(edge),
            })
            .radius(CornerRadii::all((self.height - edge * 2.0) / 2.0))
            .transition(StyleTransition::liquid(self.leads_right))
    }
}

impl Render for TabBar {
    fn render(&mut self, cx: &mut Context<Self>) -> Element {
        let highlighted = self
            .drag
            .and_then(|x| self.index_at(x))
            .unwrap_or(self.selected);
        let radius = self.height / 2.0;
        let pane = pill(Color::TRANSPARENT, radius)
            .backdrop_filter(LiquidGlass::regular().blur(2.0).filter());
        let lens = self.lens();
        let resting = self.droplet_layer(Element::container([]).background(if lens {
            Color::TRANSPARENT
        } else {
            self.palette.pill
        }));
        // Above the labels, so the lens bends them.
        let mut glass = self.droplet_layer(Element::container([]));
        if lens {
            glass = glass.backdrop_filter(LiquidGlass::lens().filter());
        }
        let mut touch = place(Element::container([]), 0.0, 0.0, self.width, self.height)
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
            touch = touch.on(cx.listener(kind, move |bar, event, cx| {
                bar.handle(event, kind, cx);
            }));
        }
        Element::container([
            place(pane, 0.0, 0.0, self.width, self.height),
            resting,
            self.labels_row(highlighted),
            glass,
            touch,
        ])
        .semantics(Semantics::new(Role::TabList))
        .size(Dimensions {
            width: length(self.width),
            height: length(self.height),
        })
        .keyed(self.key.clone())
    }

    fn animation_frame(&mut self, frame: Frame, cx: &mut Context<Self>) {
        self.advance(frame.elapsed.into());
        cx.notify();
    }

    fn wants_animation_frame(&self) -> bool {
        !self.pressed && (!self.settle.is_zero() || !self.land.is_zero())
    }

    fn layout_changed(&mut self, layout: &LayoutSnapshot, _cx: &mut Context<Self>) {
        if let Some(bounds) = layout.bounds(&self.key) {
            self.set_bounds(bounds);
        }
    }
}
