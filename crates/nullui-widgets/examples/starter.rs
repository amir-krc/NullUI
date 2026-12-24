//! An HIG-style starter screen: large title, grouped card, button, slider and tab bar.
//!
//! Run with `cargo run -p nullui-widgets --example starter`. `AGENTS.md` uses
//! this file as the template for new applications.

use nullui_accessibility::{Role, Semantics};
use nullui_core::ColorScheme;
use nullui_paint::{Color, CornerRadii};
use nullui_platform::{
    ApplicationConfig, ApplicationId, ApplicationIdentity, IconSet, WindowConfig,
};
use nullui_render::RendererConfig;
use nullui_runtime::{Context, Entity, LayoutSnapshot, Render, Subscription};
use nullui_text::TextStyle;
use nullui_ui::{
    AlignItems, CursorIcon, Dimensions, Element, EventType, FocusPolicy, Interaction,
    JustifyContent, KeyboardActivation, length, percent, sides,
};
use nullui_widgets::{Palette, Slider, SliderChanged, TabBar, TabItem, TabSelected};

/// Semantic colors, chosen once per color scheme.
struct Theme {
    background: Color,
    surface: Color,
    label: Color,
    secondary: Color,
    accent: Color,
}

impl Theme {
    /// Returns the colors for `scheme`.
    fn new(scheme: ColorScheme) -> Self {
        let rgb = |r: u8, g: u8, b: u8| {
            Color::srgb(
                f32::from(r) / 255.0,
                f32::from(g) / 255.0,
                f32::from(b) / 255.0,
            )
        };
        match scheme {
            ColorScheme::Dark => Self {
                background: rgb(0, 0, 0),
                surface: rgb(28, 28, 30),
                label: rgb(255, 255, 255),
                secondary: rgb(174, 174, 178),
                accent: rgb(10, 112, 235),
            },
            ColorScheme::Light => Self {
                background: rgb(242, 242, 247),
                surface: rgb(255, 255, 255),
                label: rgb(0, 0, 0),
                secondary: rgb(99, 99, 102),
                accent: rgb(0, 102, 214),
            },
        }
    }
}

/// Returns `value` set in the given size, weight and color.
fn text(value: impl Into<String>, size: f32, weight: u16, color: Color) -> Element {
    Element::text(value.into()).text_style(TextStyle {
        font_size: size,
        line_height: (size * 1.3).round(),
        weight,
        color,
        ..TextStyle::default()
    })
}

struct Widgets {
    volume: Entity<Slider>,
    tabs: Entity<TabBar>,
    _events: [Subscription; 2],
}

#[derive(Default)]
struct App {
    widgets: Option<Widgets>,
    volume: f32,
    tab: usize,
    saved: bool,
}

impl App {
    /// Creates the child widgets and listens to them.
    fn widgets(cx: &mut Context<Self>) -> Widgets {
        let volume = cx.new_entity(Slider::new("volume").width(280.0));
        let items = ["Home", "Library", "Settings"].map(TabItem::new);
        let tabs = cx.new_entity(
            TabBar::new("tabs", items)
                .size(320.0, 56.0)
                .palette(Palette::default()),
        );
        let events = [
            cx.subscribe(&volume, |app, event: &SliderChanged, cx| {
                app.volume = event.0;
                cx.notify();
            })
            .expect("both entities are open"),
            cx.subscribe(&tabs, |app, event: &TabSelected, cx| {
                app.tab = event.0;
                cx.notify();
            })
            .expect("both entities are open"),
        ];
        Widgets {
            volume,
            tabs,
            _events: events,
        }
    }
}

impl Render for App {
    fn render(&mut self, cx: &mut Context<Self>) -> Element {
        let environment = cx.environment();
        let theme = Theme::new(environment.color_scheme);
        let insets = environment.safe_area_insets;
        if self.widgets.is_none() {
            self.widgets = Some(Self::widgets(cx));
        }
        let save = cx.callback(|app| app.saved = true);
        let button = Element::row([text(
            if self.saved { "Saved" } else { "Save" },
            17.0,
            600,
            Color::WHITE,
        )])
        .keyed("save")
        .align_items(AlignItems::CENTER)
        .justify_content(JustifyContent::CENTER)
        .size(Dimensions {
            width: percent(1.0),
            height: length(48.0),
        })
        .background(theme.accent)
        .radius(CornerRadii::all(12.0))
        .interaction(Interaction {
            focus_policy: FocusPolicy::TabStop,
            cursor: CursorIcon::Pointer,
            keyboard_activation: KeyboardActivation::EnterOrSpace,
            press_bounce_scale: Some(0.97),
            ..Interaction::default()
        })
        .semantics(Semantics::new(Role::Button))
        .on(save.direct_listener(EventType::Click));

        let widgets = self.widgets.as_ref().expect("created above");
        let card = Element::column([
            text(
                format!("Volume {:.0}", self.volume),
                15.0,
                400,
                theme.secondary,
            ),
            cx.entity(&widgets.volume),
            button,
        ])
        .gap(16.0)
        .padding(sides(16.0, 16.0))
        .align_items(AlignItems::CENTER)
        .background(theme.surface)
        .radius(CornerRadii::all(16.0))
        .size(Dimensions {
            width: length(328.0),
            height: nullui_ui::auto(),
        });
        let title = ["Home", "Library", "Settings"][self.tab.min(2)];

        Element::column([
            text(title, 34.0, 700, theme.label),
            Element::row([card]).justify_content(JustifyContent::CENTER),
            Element::container([]).grow(1.0),
            Element::row([cx.entity(&widgets.tabs)]).justify_content(JustifyContent::CENTER),
        ])
        .gap(16.0)
        .padding(sides(
            16.0 + insets.left.max(insets.right),
            16.0 + insets.top.max(insets.bottom),
        ))
        .size(Dimensions {
            width: percent(1.0),
            height: percent(1.0),
        })
        .background(theme.background)
    }

    fn layout_changed(&mut self, layout: &LayoutSnapshot, cx: &mut Context<Self>) {
        if let Some(widgets) = &self.widgets {
            cx.layout_entity(&widgets.volume, layout);
            cx.layout_entity(&widgets.tabs, layout);
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = ApplicationConfig::new(
        ApplicationIdentity::new(
            ApplicationId::new("dev.example.starter")?,
            "Starter",
            IconSet::default(),
        ),
        WindowConfig {
            title: "Starter".into(),
            ..Default::default()
        },
    );
    let renderer = RendererConfig::default().effects(nullui_effects::registry()?);
    nullui_runtime::run_app(config, renderer, App::default(), |_| {})?;
    Ok(())
}
