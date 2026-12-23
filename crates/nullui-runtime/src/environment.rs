use nullui_core::{Color, ColorScheme, Insets};

/// Read-only platform and application state for the window currently being rendered.
#[derive(Clone, Debug, PartialEq)]
pub struct WindowEnvironment {
    pub color_scheme: ColorScheme,
    pub primary: Color,
    pub reduced_motion: bool,
    pub high_contrast: bool,
    /// Native desktop blur is available and permitted for this window.
    pub desktop_backdrop_available: bool,
    /// Safe region supplied by the platform in logical pixels.
    pub safe_area_insets: Insets,
    /// Application-wide accessibility zoom factor, where `1.0` is 100%.
    pub ui_zoom: f32,
    /// Optional theme tokens; no map is allocated in ordinary environments.
    pub theme_overrides: Option<std::sync::Arc<nullui_theme::ThemeOverrides>>,
    /// Coherent resolved token values for the current application window.
    pub theme: Option<nullui_theme::ThemeSnapshot>,
}

impl Default for WindowEnvironment {
    fn default() -> Self {
        Self {
            color_scheme: ColorScheme::Light,
            primary: Color::srgb(0.10, 0.45, 0.91),
            reduced_motion: false,
            high_contrast: false,
            desktop_backdrop_available: false,
            safe_area_insets: Insets::ZERO,
            ui_zoom: 1.0,
            theme_overrides: None,
            theme: None,
        }
    }
}

impl WindowEnvironment {
    /// Returns resolved `id` from the current typed theme, if one is installed.
    #[must_use]
    pub fn theme_value(&self, id: nullui_theme::ThemeTokenId) -> Option<&nullui_theme::ThemeValue> {
        self.theme.as_ref()?.value(id)
    }
}

impl nullui_theme::ThemeSource for WindowEnvironment {
    fn primary_color(&self) -> Color {
        self.primary
    }
    fn theme_overrides(&self) -> Option<&nullui_theme::ThemeOverrides> {
        self.theme_overrides.as_deref()
    }
}

/// Application-selected visual preferences for a window.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThemeRequest {
    pub color_scheme: Option<ColorScheme>,
    pub primary: Option<Color>,
}
