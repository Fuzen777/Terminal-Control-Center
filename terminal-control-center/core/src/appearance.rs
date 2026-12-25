//! Settings → Appearance: the theme and the accent color, kept in `settings.json`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// How the app looks. Settings → Appearance edits it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct AppearanceSettings {
    /// Light or dark, or whichever Windows uses. The window (its title bar and backdrop), the UI's colors and the
    /// terminals all follow it.
    pub theme: Theme,
    /// The window's DWM backdrop effect behind translucent surfaces.
    pub backdrop: WindowBackdrop,
    /// The color of primary buttons, focus rings, links and the favorite star.
    pub accent: Accent,
    /// The color picked for `Accent::Custom`, as `#rrggbb`, kept when another accent is picked. The UI works out its
    /// shades for light and dark.
    pub custom_accent: String,
}

/// Blue's fill, what the custom accent starts as.
pub const DEFAULT_CUSTOM_ACCENT: &str = "#155dfc";

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            theme: Theme::default(),
            backdrop: WindowBackdrop::default(),
            accent: Accent::default(),
            custom_accent: DEFAULT_CUSTOM_ACCENT.to_owned(),
        }
    }
}

impl AppearanceSettings {
    /// The settings with a custom accent that's a `#rrggbb` color, in lowercase, else the one it starts as.
    pub fn checked(mut self) -> Self {
        let color = self.custom_accent.trim().to_ascii_lowercase();
        self.custom_accent = if is_hex_color(&color) {
            color
        } else {
            DEFAULT_CUSTOM_ACCENT.to_owned()
        };
        self
    }
}

fn is_hex_color(color: &str) -> bool {
    let Some(digits) = color.strip_prefix('#') else {
        return false;
    };
    digits.len() == 6 && digits.chars().all(|digit| digit.is_ascii_hexdigit())
}

/// Settings → Appearance's accent colors, each with a shade for light and one for dark (`index.css`, `data-accent`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Accent {
    /// The signature blue, the one the app ships with.
    #[default]
    Blue,
    Indigo,
    Teal,
    Green,
    Amber,
    Rose,
    Purple,
    /// The color in `AppearanceSettings::custom_accent`.
    Custom,
}

/// The window backdrop painted behind translucent surfaces in Settings → Appearance.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum WindowBackdrop {
    /// Windows 11's wallpaper-tinted Mica backdrop.
    Mica,
    /// Frosted Acrylic translucency showing windows behind Terminal Control Center.
    Acrylic,
    /// Solid opaque background matching the active theme.
    #[default]
    Solid,
}

/// Resolves the requested backdrop against OS capabilities, falling back to `Solid` when unsupported.
pub fn effective_backdrop(
    requested: WindowBackdrop,
    supports_mica: bool,
    supports_acrylic: bool,
) -> WindowBackdrop {
    match requested {
        WindowBackdrop::Mica if supports_mica => WindowBackdrop::Mica,
        WindowBackdrop::Acrylic if supports_acrylic => WindowBackdrop::Acrylic,
        WindowBackdrop::Solid | WindowBackdrop::Mica | WindowBackdrop::Acrylic => {
            WindowBackdrop::Solid
        }
    }
}

/// Whether the app is light or dark.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Theme {
    /// Whichever Windows uses for apps, following it when it changes.
    #[default]
    Auto,
    Light,
    Dark,
}

/// The concrete light or dark appearance shown on screen (resolving `Theme::Auto`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ResolvedTheme {
    Light,
    Dark,
}

impl ResolvedTheme {
    /// Builds a resolved theme from whether dark mode is active.
    pub fn from_dark(is_dark: bool) -> Self {
        if is_dark { Self::Dark } else { Self::Light }
    }

    /// Whether dark mode is active.
    pub fn is_dark(self) -> bool {
        self == Self::Dark
    }
}

/// Resolves a configured `Theme` against Windows' current dark-mode state.
pub fn resolve_theme(theme: Theme, windows_dark: bool) -> ResolvedTheme {
    match theme {
        Theme::Light => ResolvedTheme::Light,
        Theme::Dark => ResolvedTheme::Dark,
        Theme::Auto => ResolvedTheme::from_dark(windows_dark),
    }
}

/// Whether live OS light/dark changes should update the window backdrop and UI.
pub fn should_follow_os_theme_change(configured: Theme) -> bool {
    configured == Theme::Auto
}

/// Converts Windows' `AppsUseLightTheme` `REG_DWORD` value into whether dark mode is active (`0` = dark).
pub fn parse_apps_use_light_theme(value: Option<u32>) -> Option<bool> {
    value.map(|data| data == 0)
}

/// Whether Windows apps use dark mode (`AppsUseLightTheme == 0`), or `None` when unreadable or not on Windows.
#[cfg(windows)]
pub fn windows_prefers_dark() -> Option<bool> {
    use std::ptr;

    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};

    let key: Vec<u16> = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"
        .encode_utf16()
        .chain(Some(0))
        .collect();
    let name: Vec<u16> = "AppsUseLightTheme".encode_utf16().chain(Some(0)).collect();
    let mut data: u32 = 0;
    let mut size = size_of::<u32>() as u32;
    // SAFETY: the key and value name are NUL-terminated and live through the call; `size` matches `data`.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            name.as_ptr(),
            RRF_RT_REG_DWORD,
            ptr::null_mut(),
            (&mut data as *mut u32).cast(),
            &mut size,
        )
    };
    if status != ERROR_SUCCESS {
        return None;
    }
    parse_apps_use_light_theme(Some(data))
}

#[cfg(not(windows))]
pub fn windows_prefers_dark() -> Option<bool> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_a_custom_accent_only_when_it_is_a_color() {
        let with = |color: &str| {
            AppearanceSettings {
                custom_accent: color.to_owned(),
                ..AppearanceSettings::default()
            }
            .checked()
            .custom_accent
        };
        assert_eq!(with(" #A1B2C3 "), "#a1b2c3");
        assert_eq!(with("#12345"), DEFAULT_CUSTOM_ACCENT);
        assert_eq!(with("red"), DEFAULT_CUSTOM_ACCENT);
        assert_eq!(with("#12345g"), DEFAULT_CUSTOM_ACCENT);
    }

    #[test]
    fn starts_blue_and_following_windows() {
        let settings: AppearanceSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(settings, AppearanceSettings::default());
        assert_eq!(settings.accent, Accent::Blue);
        assert_eq!(settings.theme, Theme::Auto);
        assert_eq!(settings.backdrop, WindowBackdrop::Solid);
        assert_eq!(serde_json::to_string(&Accent::Blue).unwrap(), r#""blue""#);
        assert_eq!(
            serde_json::to_string(&WindowBackdrop::Solid).unwrap(),
            r#""solid""#
        );
        assert_eq!(
            serde_json::to_string(&WindowBackdrop::Mica).unwrap(),
            r#""mica""#
        );
        assert_eq!(
            serde_json::to_string(&WindowBackdrop::Acrylic).unwrap(),
            r#""acrylic""#
        );
    }

    #[test]
    fn resolves_effective_backdrop_from_os_support() {
        assert_eq!(
            effective_backdrop(WindowBackdrop::Mica, true, true),
            WindowBackdrop::Mica
        );
        assert_eq!(
            effective_backdrop(WindowBackdrop::Acrylic, true, true),
            WindowBackdrop::Acrylic
        );
        assert_eq!(
            effective_backdrop(WindowBackdrop::Solid, true, true),
            WindowBackdrop::Solid
        );

        assert_eq!(
            effective_backdrop(WindowBackdrop::Mica, false, true),
            WindowBackdrop::Solid
        );
        assert_eq!(
            effective_backdrop(WindowBackdrop::Acrylic, false, true),
            WindowBackdrop::Acrylic
        );

        assert_eq!(
            effective_backdrop(WindowBackdrop::Mica, false, false),
            WindowBackdrop::Solid
        );
        assert_eq!(
            effective_backdrop(WindowBackdrop::Acrylic, false, false),
            WindowBackdrop::Solid
        );
    }

    #[test]
    fn resolves_theme_and_parses_windows_preference() {
        assert_eq!(resolve_theme(Theme::Light, false), ResolvedTheme::Light);
        assert_eq!(resolve_theme(Theme::Light, true), ResolvedTheme::Light);
        assert_eq!(resolve_theme(Theme::Dark, false), ResolvedTheme::Dark);
        assert_eq!(resolve_theme(Theme::Dark, true), ResolvedTheme::Dark);
        assert_eq!(resolve_theme(Theme::Auto, false), ResolvedTheme::Light);
        assert_eq!(resolve_theme(Theme::Auto, true), ResolvedTheme::Dark);

        assert!(should_follow_os_theme_change(Theme::Auto));
        assert!(!should_follow_os_theme_change(Theme::Light));
        assert!(!should_follow_os_theme_change(Theme::Dark));

        assert_eq!(parse_apps_use_light_theme(Some(0)), Some(true));
        assert_eq!(parse_apps_use_light_theme(Some(1)), Some(false));
        assert_eq!(parse_apps_use_light_theme(None), None);

        assert_eq!(ResolvedTheme::from_dark(true), ResolvedTheme::Dark);
        assert!(ResolvedTheme::Dark.is_dark());
        assert_eq!(ResolvedTheme::from_dark(false), ResolvedTheme::Light);
        assert!(!ResolvedTheme::Light.is_dark());
        assert_eq!(
            serde_json::to_string(&ResolvedTheme::Light).unwrap(),
            r#""light""#
        );
        assert_eq!(
            serde_json::to_string(&ResolvedTheme::Dark).unwrap(),
            r#""dark""#
        );
    }
}
