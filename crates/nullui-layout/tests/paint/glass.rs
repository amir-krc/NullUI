//! Liquid-glass panes painted from ordinary elements.

use nullui_core::Size;
use nullui_layout::LayoutEngine;
use nullui_paint::{
    DisplayCommand, EffectInstance, Filter, LIQUID_GLASS_ID, LIQUID_GLASS_SHADOW_ID, LayerMask,
    LayerStyle,
};
use nullui_text::TextEngine;
use nullui_ui::{Element, UiTree, length};

#[test]
fn a_glass_backdrop_gets_a_shadow_layer_and_a_continuous_mask() {
    let pane = Element::container([])
        .width(length(100.0))
        .height(length(40.0))
        .backdrop_filter(Filter::Effect(EffectInstance::new(
            LIQUID_GLASS_ID,
            Vec::<nullui_paint::EffectArgument>::new(),
        )));
    let mut ui = UiTree::new(pane);
    let output = LayoutEngine::new()
        .compute(&mut ui, &mut TextEngine::new(), Size::new(300.0, 200.0))
        .unwrap();
    let layers: Vec<&LayerStyle> = output
        .display_list
        .commands()
        .iter()
        .filter_map(|command| match command {
            DisplayCommand::BeginLayer(style) => Some(style),
            _ => None,
        })
        .collect();
    assert_eq!(layers.len(), 2);
    assert!(matches!(
        &layers[0].backdrop_filters[0],
        Filter::Effect(effect) if effect.id == LIQUID_GLASS_SHADOW_ID
    ));
    assert!(matches!(layers[1].mask, LayerMask::Continuous(_)));
    output.display_list.validate().unwrap();
}
