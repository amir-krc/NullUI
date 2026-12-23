use nullui_core::Rect;
use nullui_paint::{
    CornerRadii, DisplayList, EffectInstance, EffectValue, Filter, LayerStyle, glass_pane,
};

mod passes;
pub(crate) use passes::definitions;

pub use nullui_paint::{LIQUID_GLASS_CLEAR_ID, LIQUID_GLASS_ID, LIQUID_GLASS_SHADOW_ID};

/// Light or dark face of a liquid-glass pane.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum GlassAppearance {
    /// Bright, milky face.
    Light,
    /// Dim face for dark interfaces.
    Dark,
    /// Chosen from the mean brightness behind the pane.
    #[default]
    Auto,
}

fn finite(value: f32, fallback: f32) -> f32 {
    if value.is_finite() { value } else { fallback }
}

/// A liquid-glass material: frost, edge refraction and overhead light.
/// Lengths are logical pixels; dispersion, color controls and depth are dimensionless.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LiquidGlass {
    /// Maximum inward lens displacement in logical pixels.
    pub refraction: f32,
    /// Spectral dispersion amount.
    pub chromatic_aberration: f32,
    /// Gaussian blur sigma in logical pixels.
    pub blur: f32,
    /// Reflection intensity on the glass rim.
    pub highlight: f32,
    /// Depth of the refracting rim in logical pixels.
    pub edge_width: f32,
    /// Color saturation adjustment.
    pub saturation: f32,
    /// Linear brightness adjustment.
    pub brightness: f32,
    /// Contrast adjustment around mid-gray.
    pub contrast: f32,
    /// Whether radial depth contributes to the refraction normal.
    pub depth_effect: bool,
    /// Linear RGB and mix amount; does not change source coverage.
    pub tint: [f32; 4],
    /// How strongly the light or dark tone range is applied (0–1).
    pub tone: f32,
    /// Corner continuity: 0 is a circular arc, 1 a squircle.
    pub smoothing: f32,
    /// Light, dark or automatic face.
    pub appearance: GlassAppearance,
    /// Zoom of the backdrop seen through the pane; `1` leaves it unscaled.
    pub magnification: f32,
}
impl Default for LiquidGlass {
    fn default() -> Self {
        Self::new()
    }
}
impl LiquidGlass {
    /// Creates the frosted `regular` material.
    #[must_use]
    pub const fn new() -> Self {
        Self::regular()
    }
    /// The lifted droplet of a tab bar: a clear, slightly magnifying centre
    /// with refraction and colour fringes confined to a ring around the edge.
    #[must_use]
    pub const fn lens() -> Self {
        let mut glass = Self::clear();
        glass.refraction = 9.0;
        glass.edge_width = 20.0;
        glass.chromatic_aberration = 0.14;
        glass.highlight = 0.45;
        glass.magnification = 1.08;
        glass
    }
    /// Frosted glass that keeps content on top readable.
    #[must_use]
    pub const fn regular() -> Self {
        Self {
            refraction: 14.0,
            chromatic_aberration: 0.0,
            blur: 6.0,
            highlight: 0.8,
            edge_width: 15.0,
            saturation: 1.15,
            brightness: 0.0,
            contrast: 1.0,
            depth_effect: false,
            tint: [0.0, 0.0, 0.0, 0.0],
            tone: 1.0,
            smoothing: 1.0,
            appearance: GlassAppearance::Auto,
            magnification: 1.0,
        }
    }
    /// Sharp glass for media: only the rim bends and catches light.
    #[must_use]
    pub const fn clear() -> Self {
        let mut glass = Self::regular();
        glass.blur = 0.0;
        glass.tone = 0.0;
        glass.saturation = 1.0;
        glass.chromatic_aberration = 0.12;
        glass.refraction = 10.0;
        glass.edge_width = 18.0;
        glass
    }
    /// Strength of the light or dark tone range (0–1).
    /// * `value` — zero keeps the backdrop's own brightness.
    #[must_use]
    pub const fn tone(mut self, value: f32) -> Self {
        self.tone = value;
        self
    }
    /// Corner continuity (0–1).
    /// * `value` — 0 for circular arcs, 1 for squircle corners.
    #[must_use]
    pub const fn smoothing(mut self, value: f32) -> Self {
        self.smoothing = value;
        self
    }
    /// Chooses the light, dark or automatic face.
    /// * `value` — face appearance.
    #[must_use]
    pub const fn appearance(mut self, value: GlassAppearance) -> Self {
        self.appearance = value;
        self
    }
    /// Maximum inward lens displacement, in logical pixels (0–64).
    /// * `value` — refraction distance in logical pixels.
    #[must_use]
    pub const fn refraction(mut self, value: f32) -> Self {
        self.refraction = value;
        self
    }
    /// Spectral dispersion amount (0–1); 1 matches Backdrop’s enabled setting.
    /// * `value` — chromatic dispersion amount.
    #[must_use]
    pub const fn chromatic_aberration(mut self, value: f32) -> Self {
        self.chromatic_aberration = value;
        self
    }
    /// Gaussian blur sigma in logical pixels (0–16); zero keeps details sharp.
    /// * `value` — blur sigma in logical pixels.
    #[must_use]
    pub const fn blur(mut self, value: f32) -> Self {
        self.blur = value;
        self
    }
    /// Directional reflection on the glass rim (0–1).
    /// * `value` — rim highlight strength.
    #[must_use]
    pub const fn highlight(mut self, value: f32) -> Self {
        self.highlight = value;
        self
    }
    /// Depth of the refracting rim, in logical pixels (0–64).
    /// * `value` — rim depth in logical pixels.
    #[must_use]
    pub const fn edge_width(mut self, value: f32) -> Self {
        self.edge_width = value;
        self
    }
    /// Color saturation (0–4); 1 preserves source saturation.
    /// * `value` — saturation multiplier.
    #[must_use]
    pub const fn saturation(mut self, value: f32) -> Self {
        self.saturation = value;
        self
    }
    /// Linear brightness adjustment (−1–1).
    /// * `value` — linear brightness adjustment.
    #[must_use]
    pub const fn brightness(mut self, value: f32) -> Self {
        self.brightness = value;
        self
    }
    /// Linear contrast around mid-gray (0–4).
    /// * `value` — contrast multiplier.
    #[must_use]
    pub const fn contrast(mut self, value: f32) -> Self {
        self.contrast = value;
        self
    }
    /// Blend radial depth into the rounded rectangle's refraction normal.
    /// * `value` — whether to include the radial depth effect.
    #[must_use]
    pub const fn depth_effect(mut self, value: bool) -> Self {
        self.depth_effect = value;
        self
    }
    /// Linear RGB plus tint amount. Alpha does not change source coverage.
    /// * `value` — linear red, green, blue, and tint amount.
    #[must_use]
    pub const fn tint(mut self, value: [f32; 4]) -> Self {
        self.tint = value;
        self
    }
    /// Converts this preset into a paint filter.
    #[must_use]
    pub fn filter(self) -> Filter {
        let id = if finite(self.blur, 0.0) > 0.0 {
            LIQUID_GLASS_ID
        } else {
            LIQUID_GLASS_CLEAR_ID
        };
        Filter::Effect(
            EffectInstance::new(
                id,
                [
                    (
                        "refraction",
                        EffectValue::LogicalPixels(finite(self.refraction, 0.0).clamp(0.0, 64.0)),
                    ),
                    (
                        "chromatic-aberration",
                        EffectValue::F32(finite(self.chromatic_aberration, 0.0).clamp(0.0, 1.0)),
                    ),
                    (
                        "blur",
                        EffectValue::LogicalPixels(finite(self.blur, 0.0).clamp(0.0, 16.0)),
                    ),
                    (
                        "highlight",
                        EffectValue::F32(finite(self.highlight, 0.0).clamp(0.0, 1.0)),
                    ),
                    (
                        "edge-width",
                        EffectValue::LogicalPixels(finite(self.edge_width, 0.0).clamp(0.0, 64.0)),
                    ),
                    (
                        "saturation",
                        EffectValue::F32(finite(self.saturation, 1.5).clamp(0.0, 4.0)),
                    ),
                    (
                        "brightness",
                        EffectValue::F32(finite(self.brightness, 0.0).clamp(-1.0, 1.0)),
                    ),
                    (
                        "contrast",
                        EffectValue::F32(finite(self.contrast, 1.0).clamp(0.0, 4.0)),
                    ),
                    ("depth-effect", EffectValue::Bool(self.depth_effect)),
                    (
                        "tint",
                        EffectValue::Vec4(self.tint.map(|v| finite(v, 0.0).clamp(0.0, 1.0))),
                    ),
                    ("unit", EffectValue::LogicalPixels(1.0)),
                    (
                        "tone",
                        EffectValue::F32(finite(self.tone, 1.0).clamp(0.0, 1.0)),
                    ),
                    (
                        "smoothing",
                        EffectValue::F32(finite(self.smoothing, 1.0).clamp(0.0, 1.0)),
                    ),
                    ("appearance", EffectValue::I32(self.appearance as i32)),
                    ("magnification", EffectValue::F32(self.magnification)),
                ],
            )
            .expansion(
                finite(self.refraction, 0.0).clamp(0.0, 64.0)
                    * (1.0 + finite(self.chromatic_aberration, 0.0).clamp(0.0, 1.0))
                    + 3.0 * finite(self.blur, 0.0).clamp(0.0, 16.0),
            ),
        )
    }
    /// Paints a complete pane (shadow, hairline and glass) into a display list.
    ///
    /// * `scene` — list receiving two empty layers above its current content.
    /// * `bounds` — pane rectangle in logical pixels.
    /// * `radius` — corner radius in logical pixels.
    pub fn paint(self, scene: &mut DisplayList, bounds: Rect, radius: f32) {
        let radii = CornerRadii::all(finite(radius, 0.0).max(0.0));
        let mut pane = LayerStyle::new(bounds).backdrop(self.filter());
        if let Some(glass) = glass_pane(&pane.backdrop_filters, bounds, radii) {
            scene.begin_layer(glass.shadow);
            scene.end_layer();
            pane.mask = glass.mask;
        }
        scene.begin_layer(pane);
        scene.end_layer();
    }
}
