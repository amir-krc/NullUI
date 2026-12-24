//! Shows the liquid-glass slider and tab bar over a striped backdrop.
//!
//! Run with `cargo run -p nullui-widgets --example glass`.

use nullui_paint::{Color, CornerRadii};
use nullui_platform::{
    ApplicationConfig, ApplicationId, ApplicationIdentity, IconSet, WindowConfig,
};
use nullui_render::RendererConfig;
use nullui_runtime::{Context, Entity, LayoutSnapshot, Render};
use nullui_ui::{
    AlignItems, Dimensions, Element, JustifyContent, LengthPercentageAuto, Position, Sides, length,
    percent,
};
use nullui_widgets::{Slider, TabBar, TabItem};

#[derive(Default)]
struct Demo {
    widgets: Option<(Entity<Slider>, Entity<TabBar>)>,
}

impl Render for Demo {
    fn render(&mut self, cx: &mut Context<Self>) -> Element {
        let (slider, tabs) = self.widgets.get_or_insert_with(|| {
            let items = ["Home", "Search", "Music", "Profile"].map(|label| {
                let dot = |color| {
                    Element::container([])
                        .background(color)
                        .radius(CornerRadii::all(9.0))
                        .size(Dimensions {
                            width: length(18.0),
                            height: length(18.0),
                        })
                };
                TabItem::new(label)
                    .icon(dot(Color::srgb(0.11, 0.11, 0.12)))
                    .active_icon(dot(Color::srgb(0.04, 0.52, 1.0)))
            });
            (
                cx.new_entity(Slider::new("volume").width(280.0)),
                cx.new_entity(TabBar::new("tabs", items).size(360.0, 64.0)),
            )
        });
        let stripes = (0..20).map(|index| {
            let hue = (index % 10) as f32 * 36.0;
            Element::container([])
                .background(Color::hsva(hue, 0.55, 0.95, 1.0))
                .radius(CornerRadii::all(8.0))
                .size(Dimensions {
                    width: percent(1.0),
                    height: length(28.0),
                })
        });
        let controls = Element::column([cx.entity(slider), cx.entity(tabs)])
            .gap(36.0)
            .align_items(AlignItems::CENTER)
            .justify_content(JustifyContent::CENTER)
            .position(Position::Absolute)
            .absolute(Sides {
                left: LengthPercentageAuto::length(0.0),
                right: LengthPercentageAuto::length(0.0),
                top: LengthPercentageAuto::length(0.0),
                bottom: LengthPercentageAuto::length(0.0),
            });
        let backdrop = Element::column(stripes).size(Dimensions {
            width: percent(1.0),
            height: percent(1.0),
        });
        Element::container([backdrop, controls])
            .background(Color::WHITE)
            .size(Dimensions {
                width: percent(1.0),
                height: percent(1.0),
            })
    }

    fn layout_changed(&mut self, layout: &LayoutSnapshot, cx: &mut Context<Self>) {
        if let Some((slider, tabs)) = &self.widgets {
            cx.layout_entity(slider, layout);
            cx.layout_entity(tabs, layout);
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = ApplicationConfig::new(
        ApplicationIdentity::new(
            ApplicationId::new("dev.nullui.glass")?,
            "NullUI glass",
            IconSet::default(),
        ),
        WindowConfig {
            title: "NullUI glass".into(),
            ..Default::default()
        },
    );
    let renderer = RendererConfig::default().effects(nullui_effects::registry()?);
    nullui_runtime::run_app(config, renderer, Demo::default(), |_| {})?;
    Ok(())
}
