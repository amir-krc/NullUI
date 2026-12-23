//! Renderer-independent geometry of a liquid-glass pane.
//!
//! The effect crate supplies the shaders. This module lets layout and display-list
//! producers add the pane's shadow layer and corner mask without depending on them.

use nullui_core::{Point, Rect, Size};

use crate::{CornerRadii, EffectId, EffectInstance, EffectValue, Filter, LayerMask, LayerStyle};

/// Registry identifier for the frosted liquid-glass effect.
pub const LIQUID_GLASS_ID: EffectId = EffectId::new("nullui.liquid-glass");
/// Registry identifier for the unblurred (clear) liquid-glass effect.
pub const LIQUID_GLASS_CLEAR_ID: EffectId = EffectId::new("nullui.liquid-glass-clear");
/// Registry identifier for the pane's drop shadow and hairline.
pub const LIQUID_GLASS_SHADOW_ID: EffectId = EffectId::new("nullui.liquid-glass-shadow");

/// Space around a pane that its shadow may paint, in logical pixels.
const SHADOW_MARGIN: f32 = 40.0;

/// Corner mask and underlying shadow layer of one glass pane.
pub struct GlassPane {
    /// Layer to open and close immediately before the pane.
    pub shadow: LayerStyle,
    /// Mask the pane layer must use.
    pub mask: LayerMask,
}

/// Returns the pane geometry when `filters` contain a liquid-glass face.
///
/// * `filters` — backdrop filters of the pane layer.
/// * `bounds` — pane rectangle in logical pixels.
/// * `radii` — requested corner radii; a pane uses the largest for all corners.
#[must_use]
pub fn glass_pane(filters: &[Filter], bounds: Rect, radii: CornerRadii) -> Option<GlassPane> {
    let face = filters.iter().find_map(|filter| match filter {
        Filter::Effect(effect)
            if effect.id == LIQUID_GLASS_ID || effect.id == LIQUID_GLASS_CLEAR_ID =>
        {
            Some(effect)
        }
        _ => None,
    })?;
    let smoothing = face
        .parameters
        .iter()
        .find_map(|argument| match argument.value {
            EffectValue::F32(value) if argument.name.as_ref() == "smoothing" => Some(value),
            _ => None,
        })
        .unwrap_or(1.0);
    let radius = radii
        .as_array()
        .into_iter()
        .fold(0.0_f32, f32::max)
        .min(bounds.size.width.min(bounds.size.height) * 0.5)
        .max(0.0);
    let outer = Rect::new(
        Point::new(
            bounds.origin.x - SHADOW_MARGIN,
            bounds.origin.y - SHADOW_MARGIN,
        ),
        Size::new(
            bounds.size.width + SHADOW_MARGIN * 2.0,
            bounds.size.height + SHADOW_MARGIN * 2.0,
        ),
    );
    let shadow = EffectInstance::new(
        LIQUID_GLASS_SHADOW_ID,
        [
            ("margin", EffectValue::LogicalPixels(SHADOW_MARGIN)),
            ("radius", EffectValue::LogicalPixels(radius)),
            ("smoothing", EffectValue::F32(smoothing)),
            ("unit", EffectValue::LogicalPixels(1.0)),
            ("opacity", EffectValue::F32(0.14)),
        ],
    );
    let radii = CornerRadii::all(radius);
    Some(GlassPane {
        shadow: LayerStyle::new(outer).backdrop(Filter::Effect(shadow)),
        mask: if smoothing > 0.0 {
            LayerMask::Continuous(radii)
        } else {
            LayerMask::Rounded(radii)
        },
    })
}
