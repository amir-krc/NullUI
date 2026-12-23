//! Parameter schemas and render passes of the liquid-glass effects.

use nullui_render::{
    EffectDamage, EffectDefinition, EffectParameter, EffectParameterType as Type,
    EffectPassDefinition,
};

use super::{LIQUID_GLASS_CLEAR_ID, LIQUID_GLASS_ID, LIQUID_GLASS_SHADOW_ID};

const SHAPE: &str = include_str!("../shaders/effects/liquid_glass_shape.wgsl");
const BLUR: &str = include_str!("../shaders/effects/liquid_glass_blur.wgsl");
const FACE: &str = include_str!("../shaders/effects/liquid_glass.wgsl");
const SHADOW: &str = include_str!("../shaders/effects/liquid_glass_shadow.wgsl");

/// Returns the parameters shared by the frosted and clear panes, in shader order.
fn parameters() -> Vec<EffectParameter> {
    [
        ("refraction", Type::LogicalPixels),
        ("chromatic-aberration", Type::F32),
        ("blur", Type::LogicalPixels),
        ("highlight", Type::F32),
        ("edge-width", Type::LogicalPixels),
        ("saturation", Type::F32),
        ("brightness", Type::F32),
        ("contrast", Type::F32),
        ("depth-effect", Type::Bool),
        ("tint", Type::Vec4),
        ("unit", Type::LogicalPixels),
        ("tone", Type::F32),
        ("smoothing", Type::F32),
        ("appearance", Type::I32),
        ("magnification", Type::F32),
    ]
    .into_iter()
    .map(|(name, kind)| EffectParameter::new(name, kind))
    .collect()
}

/// Returns the pass that shades the glass face.
fn face() -> EffectPassDefinition {
    EffectPassDefinition::fragment("glass", format!("{SHAPE}\n{FACE}"))
}

/// Returns a blur-chain pass named `name` that evaluates `call` at `1 / divisor` scale.
fn blur(name: &'static str, divisor: u32, call: &str) -> EffectPassDefinition {
    let entry = format!(
        "fn nullui_effect(uv: vec2<f32>, source: vec4<f32>, backdrop: vec4<f32>) -> vec4<f32> {{ return {call}; }}"
    );
    EffectPassDefinition::fragment(name, format!("{BLUR}\n{entry}")).downsampled(divisor)
}

/// Returns the frosted pane, clear pane and shadow definitions.
pub(crate) fn definitions() -> [EffectDefinition; 3] {
    let frosted = EffectDefinition::new(
        LIQUID_GLASS_ID,
        parameters(),
        [
            blur("half", 2, "glass_downsample(uv)"),
            blur("quarter", 4, "glass_downsample(uv)"),
            blur(
                "blur-x",
                4,
                "glass_blur_axis(uv, source, vec2<f32>(1.0, 0.0))",
            ),
            blur(
                "blur-y",
                4,
                "glass_blur_axis(uv, source, vec2<f32>(0.0, 1.0))",
            ),
            face(),
        ],
    );
    let clear = EffectDefinition::new(LIQUID_GLASS_CLEAR_ID, parameters(), [face()]);
    let shadow = EffectDefinition::new(
        LIQUID_GLASS_SHADOW_ID,
        [
            EffectParameter::new("margin", Type::LogicalPixels),
            EffectParameter::new("radius", Type::LogicalPixels),
            EffectParameter::new("smoothing", Type::F32),
            EffectParameter::new("unit", Type::LogicalPixels),
            EffectParameter::new("opacity", Type::F32),
        ],
        [EffectPassDefinition::fragment(
            "shadow",
            format!("{SHAPE}\n{SHADOW}"),
        )],
    );
    [frosted, clear, shadow].map(|definition| definition.damage(EffectDamage::Bounded))
}
