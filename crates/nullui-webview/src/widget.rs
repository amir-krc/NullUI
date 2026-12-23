use nullui_ui::Element;

use crate::WebViewState;

/// A layout slot; its retained session is registered with the native host separately.
pub struct WebView<'a> {
    state: &'a WebViewState,
}

impl<'a> WebView<'a> {
    /// Creates a layout slot for a retained WebView session.
    /// `state` is the retained session mounted by this slot.
    #[must_use]
    pub const fn new(state: &'a WebViewState) -> Self {
        Self { state }
    }

    #[must_use]
    /// Builds the container element that hosts this session.
    pub fn build(self) -> Element {
        Element::container([])
            .native_content(nullui_ui::NativeContent::new(
                self.state.id().0,
                self.state.clone(),
            ))
            .keyed(format!("nullui-webview-{}", self.state.id().0))
            .min_width(nullui_ui::length(0.0))
            .min_height(nullui_ui::length(0.0))
            .user_select(nullui_ui::UserSelect::None)
    }
}
