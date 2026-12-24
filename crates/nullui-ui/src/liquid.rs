use nullui_animation::{SpringConfig, Transition};

use crate::{LayoutTarget, PropertyKey, StyleTransition, TransitionRule};

impl StyleTransition {
    /// Builds the spring set of a droplet that stretches while it travels.
    ///
    /// The leading inset uses a stiffer spring than the trailing one, and the
    /// vertical insets wobble. Returns the transition for an absolutely placed element.
    ///
    /// * `leads_right` — whether the right edge is the leading one.
    ///
    /// # Panics
    /// Never panics: every spring coefficient is a valid constant.
    #[must_use]
    pub fn liquid(leads_right: bool) -> Self {
        let spring = |stiffness, damping| {
            let config = SpringConfig {
                stiffness,
                damping,
                rest_speed: 0.05,
                rest_delta: 0.05,
                ..SpringConfig::default()
            };
            Transition::try_spring(config).expect("constant spring coefficients are valid")
        };
        let lead = spring(340.0, 27.0);
        let trail = spring(150.0, 19.0);
        let (left, right) = if leads_right {
            (trail, lead)
        } else {
            (lead, trail)
        };
        let rule = |target, transition| {
            TransitionRule::new(transition).property(PropertyKey::Layout(target))
        };
        let wobble = spring(420.0, 21.0);
        Self::new(spring(300.0, 26.0))
            .rule(rule(LayoutTarget::InsetLeftPx, left))
            .rule(rule(LayoutTarget::InsetRightPx, right))
            .rule(rule(LayoutTarget::InsetTopPx, wobble.clone()))
            .rule(rule(LayoutTarget::InsetBottomPx, wobble))
    }
}
