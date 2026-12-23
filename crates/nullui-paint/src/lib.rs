//! Renderer-independent painting primitives and ordered display lists.

mod compositor;
mod display_list;
mod effect;
mod glass;
mod gpu_canvas;
mod style;
mod vector;
mod visual;

pub use compositor::{CompositorId, CompositorLayer, CompositorPatch};
pub use display_list::{DisplayCommand, DisplayList, DisplayListError};
pub use effect::{
    BlendMode, EffectArgument, EffectId, EffectInstance, EffectValue, Filter, LayerMask,
    LayerStyle, ProfileDomain, Refraction, RenderObjectId, Shadow,
};
pub use glass::{
    GlassPane, LIQUID_GLASS_CLEAR_ID, LIQUID_GLASS_ID, LIQUID_GLASS_SHADOW_ID, glass_pane,
};
pub use gpu_canvas::{GpuCanvasId, GpuCanvasPrimitive};
pub use nullui_core::{Color, ColorInterpolation};
pub use style::{
    Border, BorderWidths, CornerRadii, Fill, ImagePrimitive, PaintStyle, Quad, QuadStyle,
};
pub use vector::{VectorAsset, VectorId, VectorPrimitive};
pub use visual::{
    BilinearGradient, ClipChain, ClipRegion, ConicGradient, GradientError, GradientStop,
    GradientStops, ImageAsset, ImageAssetError, ImageFit, ImageId, ImageSampling, LinearGradient,
    RadialGradient,
};
