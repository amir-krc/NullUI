//! Liquid-glass widgets written in Rust.
//!
//! Each widget is an entity: create it with `new_entity`, place it with
//! `Context::entity`, forward layout with `Context::layout_entity` and subscribe
//! to its events. Applications must register `nullui_effects::registry` with
//! `RendererConfig::effects`.

mod slider;
mod tab_bar;

pub use slider::{Slider, SliderChanged};
pub use tab_bar::{TabBar, TabItem, TabSelected};

use nullui_paint::{Color, CornerRadii};
use nullui_ui::{Dimensions, Element, LengthPercentageAuto, Position, Sides, length};

/// Colors shared by the widgets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    /// Highlighted label and filled track.
    pub accent: Color,
    /// Resting label.
    pub text: nullui_text::TextColor,
    /// Highlighted label.
    pub text_accent: nullui_text::TextColor,
    /// Empty slider track.
    pub track: Color,
    /// Resting selection pill.
    pub pill: Color,
    /// Resting slider thumb.
    pub thumb: Color,
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            accent: Color::srgba(10.0 / 255.0, 132.0 / 255.0, 1.0, 1.0),
            text: Color::srgb(28.0 / 255.0, 28.0 / 255.0, 30.0 / 255.0),
            text_accent: Color::srgb(0.0 / 255.0, 96.0 / 255.0, 223.0 / 255.0),
            track: Color::srgba(120.0 / 255.0, 120.0 / 255.0, 128.0 / 255.0, 80.0 / 255.0),
            pill: Color::srgba(120.0 / 255.0, 120.0 / 255.0, 128.0 / 255.0, 50.0 / 255.0),
            thumb: Color::srgba(1.0, 1.0, 1.0, 1.0),
        }
    }
}

/// Places `element` absolutely with the given `left`, `top`, `width` and `height`.
fn place(element: Element, left: f32, top: f32, width: f32, height: f32) -> Element {
    element
        .position(Position::Absolute)
        .absolute(Sides {
            left: LengthPercentageAuto::length(left),
            right: LengthPercentageAuto::auto(),
            top: LengthPercentageAuto::length(top),
            bottom: LengthPercentageAuto::auto(),
        })
        .size(Dimensions {
            width: length(width),
            height: length(height),
        })
}

/// Returns a childless box filled with `color` and rounded by `radius`.
fn pill(color: Color, radius: f32) -> Element {
    Element::container([])
        .background(color)
        .radius(CornerRadii::all(radius))
}
