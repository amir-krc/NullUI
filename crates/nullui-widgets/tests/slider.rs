//! Geometry and input behaviour of the glass slider.

use std::time::Duration;

use nullui_core::{Point, Rect, Size};
use nullui_widgets::Slider;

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

#[test]
fn slider_thumb_stays_under_the_finger() {
    let mut slider = Slider::new("slider").width(216.0);
    slider.set_bounds(Rect::new(Point::new(100.0, 0.0), Size::new(216.0, 24.0)));
    for x in [8.0, 58.0, 108.0, 208.0] {
        slider.press(Point::new(100.0 + x, 12.0));
        assert_eq!(slider.thumb_center(), x);
    }
}

#[test]
fn slider_thumb_lands_as_glass_after_release() {
    let mut slider = Slider::new("slider");
    assert!(!slider.is_glass());
    slider.press(Point::new(0.0, 0.0));
    slider.advance(Duration::from_secs(1));
    assert!(slider.is_glass());
    slider.release();
    slider.advance(Duration::from_millis(319));
    assert!(slider.is_glass());
    slider.advance(Duration::from_millis(1));
    assert!(!slider.is_glass());
}
