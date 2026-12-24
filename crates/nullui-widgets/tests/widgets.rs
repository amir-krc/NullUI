//! Geometry and input behaviour of the glass widgets.

use std::time::Duration;

use nullui_core::{Point, Rect, Size};
use nullui_widgets::{Slider, TabBar, TabItem};

/// Builds a four-tab bar placed at (100, 200) whose slots are 80 wide.
fn bar() -> TabBar {
    let items = ["a", "b", "c", "d"].map(TabItem::new);
    let mut bar = TabBar::new("bar", items);
    bar.set_bounds(Rect::new(Point::new(100.0, 200.0), Size::new(328.0, 64.0)));
    bar
}

#[test]
fn droplet_rests_in_the_selected_slot() {
    let mut bar = bar();
    assert_eq!(bar.droplet(), (4.0, 244.0, 4.0));
    assert!(bar.select(3));
    assert_eq!(bar.droplet(), (244.0, 4.0, 4.0));
    assert!(!bar.select(3));
    assert!(!bar.select(4));
}

#[test]
fn held_droplet_grows_past_the_bar_and_lands_after_release() {
    let mut bar = bar();
    bar.press(Point::new(100.0 + 204.0, 230.0));
    assert_eq!(bar.droplet(), (154.0, 74.0, -7.0));
    bar.drag_to(Point::new(1000.0, 230.0));
    assert_eq!(bar.droplet(), (234.0, -6.0, -7.0));
    assert_eq!(bar.release(), Some(3));
    bar.select(3);
    assert_eq!(bar.droplet().2, -7.0);
    bar.advance(Duration::from_millis(380));
    assert_eq!(bar.droplet(), (244.0, 4.0, 4.0));
    assert_eq!(bar.release(), None);
}

#[test]
fn disabled_tabs_are_skipped() {
    let items = [
        TabItem::new("a").disabled(true),
        TabItem::new("b"),
        TabItem::new("c").disabled(true),
    ];
    let mut bar = TabBar::new("bar", items).size(248.0, 64.0);
    assert_eq!(bar.selected(), 1);
    assert_eq!(bar.index_at(0.0), Some(1));
    assert_eq!(bar.index_at(240.0), Some(1));
    assert!(!bar.select(0));
    assert_eq!(TabBar::new("none", []).index_at(10.0), None);
}

#[test]
fn slider_snaps_to_steps_inside_its_range() {
    let mut slider = Slider::new("slider").range(10.0, 20.0, 4.0);
    assert_eq!(slider.value(), 10.0);
    assert!(slider.set(15.0));
    assert_eq!(slider.value(), 14.0);
    assert!(slider.set(99.0));
    assert_eq!(slider.value(), 20.0);
    assert!(!slider.set(21.0));
}
