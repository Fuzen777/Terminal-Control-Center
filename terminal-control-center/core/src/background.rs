//! The app in the background: the global shortcut that shows the window, starting with Windows, and what a run that
//! ended tells while the window is away. The app crate registers the shortcut and sends the notifications.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::runner::{RunInfo, RunState};

/// Settings → Background, kept in `settings.json`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct BackgroundSettings {
    /// The keys that show and hide the window from any app. None until the user picks some: there is no default, as
    /// the usual Ctrl+Alt chords are AltGr on Fuzen's layout.
    pub shortcut: Option<Shortcut>,
    /// Whether Windows starts the app, in the tray, at sign-in. Release builds only.
    pub start_with_windows: bool,
    /// Whether the first run's steps (the shortcut, then Start with Windows) were done or skipped.
    pub setup_done: bool,
}

/// A global shortcut: modifiers and one key, by its Windows virtual key code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Shortcut {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
    /// The Windows virtual key: A to Z (65 to 90), 0 to 9 (48 to 57), F1 to F12 (112 to 123), or Space (32).
    pub key_code: u8,
}

/// The keys a shortcut can end with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutKey {
    /// A to Z, 0 for A.
    Letter(u8),
    /// 0 to 9.
    Digit(u8),
    /// F1 to F12, 1 for F1.
    Function(u8),
    Space,
}

const VK_SPACE: u8 = 32;
const VK_0: u8 = 48;
const VK_9: u8 = 57;
const VK_A: u8 = 65;
const VK_Z: u8 = 90;
const VK_F1: u8 = 112;
const VK_F12: u8 = 123;

/// Why a shortcut can't be used. The UI words each kind.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[ts(export)]
pub enum ShortcutError {
    /// Not a letter, a digit, F1 to F12 or Space.
    #[error("that key can't be a shortcut")]
    UnsupportedKey,
    /// A letter, a digit or Space with no modifier, or Shift alone: it would take the key from typing everywhere.
    #[error("the shortcut needs Ctrl, Alt or Win")]
    NeedsModifier,
    /// Ctrl+Alt is AltGr on Fuzen's layout, which types characters.
    #[error("Ctrl+Alt is AltGr")]
    AltGr,
    /// Windows refused it: another app holds it.
    #[error("another app holds the shortcut")]
    Taken,
    #[error("{detail}")]
    NotSaved { detail: String },
}

impl Shortcut {
    pub fn key(&self) -> Option<ShortcutKey> {
        match self.key_code {
            VK_SPACE => Some(ShortcutKey::Space),
            VK_0..=VK_9 => Some(ShortcutKey::Digit(self.key_code - VK_0)),
            VK_A..=VK_Z => Some(ShortcutKey::Letter(self.key_code - VK_A)),
            VK_F1..=VK_F12 => Some(ShortcutKey::Function(self.key_code - VK_F1 + 1)),
            _ => None,
        }
    }

    /// Whether the shortcut can be registered: a key it knows, not Ctrl+Alt, and, unless it is a function key, held
    /// with Ctrl, Alt or Win.
    pub fn check(&self) -> Result<ShortcutKey, ShortcutError> {
        let key = self.key().ok_or(ShortcutError::UnsupportedKey)?;
        if self.ctrl && self.alt {
            return Err(ShortcutError::AltGr);
        }
        let types_a_character = !matches!(key, ShortcutKey::Function(_));
        if types_a_character && !(self.ctrl || self.alt || self.win) {
            return Err(ShortcutError::NeedsModifier);
        }
        Ok(key)
    }
}

/// How a run that ended is told while the window is away. None for a run still going or one the user stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunEnding {
    Succeeded {
        duration_ms: u64,
    },
    Failed {
        exit_code: Option<u32>,
        duration_ms: u64,
    },
}

impl RunEnding {
    pub fn of(state: RunState, exit_code: Option<u32>, duration_ms: u64) -> Option<Self> {
        match state {
            RunState::Succeeded => Some(Self::Succeeded { duration_ms }),
            RunState::Failed => Some(Self::Failed {
                exit_code,
                duration_ms,
            }),
            RunState::Running | RunState::Stopped => None,
        }
    }

    pub fn of_run(run: &RunInfo) -> Option<Self> {
        let duration_ms = run.ended_at?.saturating_sub(run.started_at);
        Self::of(run.state, run.exit_code, duration_ms)
    }
}

/// A run's length as its tab shows it (`src/duration.ts`): "12 s" under a minute, then "3:05", then "1:02:03".
pub fn format_duration(milliseconds: u64) -> String {
    let total_seconds = milliseconds / 1000;
    if total_seconds < 60 {
        return format!("{total_seconds} s");
    }
    let seconds = total_seconds % 60;
    let total_minutes = total_seconds / 60;
    if total_minutes < 60 {
        return format!("{total_minutes}:{seconds:02}");
    }
    format!(
        "{}:{:02}:{seconds:02}",
        total_minutes / 60,
        total_minutes % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shortcut(ctrl: bool, alt: bool, shift: bool, win: bool, key_code: u8) -> Shortcut {
        Shortcut {
            ctrl,
            alt,
            shift,
            win,
            key_code,
        }
    }

    #[test]
    fn reads_each_kind_of_key() {
        assert_eq!(
            shortcut(true, false, false, false, b'T').check(),
            Ok(ShortcutKey::Letter(19))
        );
        assert_eq!(
            shortcut(false, true, false, false, b'0').check(),
            Ok(ShortcutKey::Digit(0))
        );
        assert_eq!(
            shortcut(false, false, false, true, VK_SPACE).check(),
            Ok(ShortcutKey::Space)
        );
        assert_eq!(
            shortcut(false, false, false, false, VK_F12).check(),
            Ok(ShortcutKey::Function(12))
        );
    }

    #[test]
    fn refuses_keys_it_doesnt_know() {
        // Tab, and F13.
        assert_eq!(
            shortcut(true, false, false, false, 9).check(),
            Err(ShortcutError::UnsupportedKey)
        );
        assert_eq!(
            shortcut(true, false, false, false, 124).check(),
            Err(ShortcutError::UnsupportedKey)
        );
    }

    #[test]
    fn refuses_a_typing_key_without_a_modifier_or_with_shift_alone() {
        for key_code in [b'A', b'5', VK_SPACE] {
            assert_eq!(
                shortcut(false, false, false, false, key_code).check(),
                Err(ShortcutError::NeedsModifier)
            );
            assert_eq!(
                shortcut(false, false, true, false, key_code).check(),
                Err(ShortcutError::NeedsModifier)
            );
        }
        assert!(shortcut(false, false, true, false, VK_F1).check().is_ok());
    }

    #[test]
    fn refuses_ctrl_alt_with_or_without_more() {
        assert_eq!(
            shortcut(true, true, false, false, b'T').check(),
            Err(ShortcutError::AltGr)
        );
        assert_eq!(
            shortcut(true, true, true, true, VK_F1 + 4).check(),
            Err(ShortcutError::AltGr)
        );
    }

    #[test]
    fn tells_succeeded_and_failed_runs_only() {
        assert_eq!(
            RunEnding::of(RunState::Succeeded, Some(0), 12_400),
            Some(RunEnding::Succeeded {
                duration_ms: 12_400
            })
        );
        assert_eq!(
            RunEnding::of(RunState::Failed, Some(1), 3_000),
            Some(RunEnding::Failed {
                exit_code: Some(1),
                duration_ms: 3_000
            })
        );
        assert_eq!(RunEnding::of(RunState::Stopped, Some(1), 3_000), None);
        assert_eq!(RunEnding::of(RunState::Running, None, 0), None);
    }

    #[test]
    fn formats_durations_as_the_tabs_do() {
        assert_eq!(format_duration(12_900), "12 s");
        assert_eq!(format_duration(185_000), "3:05");
        assert_eq!(format_duration(3_723_000), "1:02:03");
    }
}
