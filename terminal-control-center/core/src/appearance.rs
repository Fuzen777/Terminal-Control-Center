//! Settings → Appearance: the theme and the accent color, kept in `settings.json`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// How the app looks. Settings → Appearance edits it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct AppearanceSettings {
    /// Light or dark, or whichever Windows uses. The window (its title bar and Mica), the UI's colors and the
    /// terminals all follow it.
    pub theme: Theme,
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
        assert_eq!(serde_json::to_string(&Accent::Blue).unwrap(), r#""blue""#);
    }
}
