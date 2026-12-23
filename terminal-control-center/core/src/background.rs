//! The app in the background: the global shortcut that shows the window, starting with Windows, and what a run that
//! ended tells while the window is away. The app crate registers the shortcut and sends the notifications.

use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::runner::{RunInfo, RunState};

/// The argument Windows starts the app with at sign-in (Start with Windows), so it starts in the tray.
pub const IN_TRAY_ARG: &str = "--in-tray";

/// The name Windows lists among its startup apps.
pub const STARTUP_NAME: &str = "Terminal Control Center";

/// What a second launch asks the running instance to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecondInstanceAction {
    /// `--quit-for-publish=<pid>`: quit only when `target_pid` matches this process and no run is in progress.
    QuitForPublish { target_pid: Option<u32> },
    /// Started with `--in-tray` (e.g. a duplicate startup launch): stay hidden in the tray.
    StayInTray,
    /// Normal manual launch: bring the main window to the front.
    FocusWindow,
}

/// Whether the command-line arguments after the executable path contain `--in-tray`.
pub fn has_in_tray_arg(args: &[String]) -> bool {
    args.iter().skip(1).any(|arg| arg == IN_TRAY_ARG)
}

/// Decides how the running instance should handle a second launch's arguments.
pub fn second_instance_action(args: &[String]) -> SecondInstanceAction {
    if let Some(rest) = args
        .get(1)
        .and_then(|arg| arg.strip_prefix("--quit-for-publish="))
    {
        return SecondInstanceAction::QuitForPublish {
            target_pid: rest.parse::<u32>().ok(),
        };
    }
    if has_in_tray_arg(args) {
        return SecondInstanceAction::StayInTray;
    }
    SecondInstanceAction::FocusWindow
}

/// Builds the command line stored in Windows' `Run` key, stripping any verbatim `\\?\` prefix.
pub fn startup_command(exe: &Path, args: &[&str]) -> String {
    let raw = exe.to_string_lossy();
    let cleaned = if let Some(rest) = raw.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{rest}")
    } else if let Some(rest) = raw.strip_prefix(r"\\?\") {
        rest.to_owned()
    } else {
        raw.into_owned()
    };
    let mut command = format!(r#""{cleaned}""#);
    for arg in args {
        command.push(' ');
        command.push_str(arg);
    }
    command
}

#[cfg(windows)]
mod autostart {
    use std::io;
    use std::path::Path;
    use std::ptr;

    use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_SET_VALUE, REG_BINARY,
        REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey, RegCreateKeyExW, RegDeleteValueW,
        RegOpenKeyExW, RegSetValueExW,
    };

    use super::{IN_TRAY_ARG, STARTUP_NAME, startup_command};

    pub(super) struct StartupKeys {
        pub(super) run: &'static str,
        pub(super) approved: &'static str,
    }

    const WINDOWS_STARTUP_KEYS: StartupKeys = StartupKeys {
        run: r"Software\Microsoft\Windows\CurrentVersion\Run",
        approved: r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
    };

    const LEGACY_HKLM_KEYS: StartupKeys = StartupKeys {
        run: r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run",
        approved: r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
    };

    /// Windows marks an enabled startup entry with `0x02` followed by eleven zero bytes.
    pub(super) const STARTUP_APPROVED_ENABLED: [u8; 12] = [0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];

    struct OpenKey(HKEY);

    impl Drop for OpenKey {
        fn drop(&mut self) {
            // SAFETY: handle came from RegCreateKeyExW/RegOpenKeyExW and is closed once.
            unsafe { RegCloseKey(self.0) };
        }
    }

    pub(super) fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(Some(0)).collect()
    }

    fn os_error(code: u32) -> io::Error {
        io::Error::from_raw_os_error(code as i32)
    }

    fn create_key(root: HKEY, path: &str) -> io::Result<OpenKey> {
        let key_path = wide(path);
        let mut handle: HKEY = ptr::null_mut();
        // SAFETY: `key_path` is NUL-terminated and outlives the call; `handle` receives the opened key.
        let status = unsafe {
            RegCreateKeyExW(
                root,
                key_path.as_ptr(),
                0,
                ptr::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_SET_VALUE,
                ptr::null(),
                &mut handle,
                ptr::null_mut(),
            )
        };
        if status == ERROR_SUCCESS {
            Ok(OpenKey(handle))
        } else {
            Err(os_error(status))
        }
    }

    fn open_key_for_write(root: HKEY, path: &str) -> io::Result<Option<OpenKey>> {
        let key_path = wide(path);
        let mut handle: HKEY = ptr::null_mut();
        // SAFETY: `key_path` is NUL-terminated and outlives the call; `handle` receives the opened key.
        let status =
            unsafe { RegOpenKeyExW(root, key_path.as_ptr(), 0, KEY_SET_VALUE, &mut handle) };
        match status {
            ERROR_SUCCESS => Ok(Some(OpenKey(handle))),
            ERROR_FILE_NOT_FOUND => Ok(None),
            code => Err(os_error(code)),
        }
    }

    fn delete_value(root: HKEY, path: &str, name: &str) -> io::Result<()> {
        let Some(key) = open_key_for_write(root, path)? else {
            return Ok(());
        };
        let value_name = wide(name);
        // SAFETY: `value_name` is NUL-terminated and `key.0` is an open handle for `KEY_SET_VALUE`.
        let status = unsafe { RegDeleteValueW(key.0, value_name.as_ptr()) };
        match status {
            ERROR_SUCCESS | ERROR_FILE_NOT_FOUND => Ok(()),
            code => Err(os_error(code)),
        }
    }

    pub(super) fn enable_in_hkcu(keys: &StartupKeys, name: &str, exe: &Path) -> io::Result<()> {
        let run_key = create_key(HKEY_CURRENT_USER, keys.run)?;
        let value_name = wide(name);
        let command = wide(&startup_command(exe, &[IN_TRAY_ARG]));
        // SAFETY: `value_name` and `command` are NUL-terminated UTF-16 slices; byte length matches `command`.
        let status = unsafe {
            RegSetValueExW(
                run_key.0,
                value_name.as_ptr(),
                0,
                REG_SZ,
                command.as_ptr().cast(),
                (command.len() * size_of::<u16>()) as u32,
            )
        };
        if status != ERROR_SUCCESS {
            return Err(os_error(status));
        }

        let approved_key = create_key(HKEY_CURRENT_USER, keys.approved)?;
        // SAFETY: `value_name` is NUL-terminated and `STARTUP_APPROVED_ENABLED` has the stated byte length.
        let status = unsafe {
            RegSetValueExW(
                approved_key.0,
                value_name.as_ptr(),
                0,
                REG_BINARY,
                STARTUP_APPROVED_ENABLED.as_ptr(),
                STARTUP_APPROVED_ENABLED.len() as u32,
            )
        };
        if status != ERROR_SUCCESS {
            return Err(os_error(status));
        }
        Ok(())
    }

    pub(super) fn disable_in_hkcu(keys: &StartupKeys, name: &str) -> io::Result<()> {
        delete_value(HKEY_CURRENT_USER, keys.run, name)?;
        delete_value(HKEY_CURRENT_USER, keys.approved, name)?;
        Ok(())
    }

    /// Best-effort cleanup of duplicate machine-wide entries written by older elevated launches.
    fn cleanup_legacy_hklm(name: &str) {
        let _ = delete_value(HKEY_LOCAL_MACHINE, LEGACY_HKLM_KEYS.run, name);
        let _ = delete_value(HKEY_LOCAL_MACHINE, LEGACY_HKLM_KEYS.approved, name);
    }

    pub fn enable(exe: &Path) -> io::Result<()> {
        enable_in_hkcu(&WINDOWS_STARTUP_KEYS, STARTUP_NAME, exe)?;
        cleanup_legacy_hklm(STARTUP_NAME);
        Ok(())
    }

    pub fn disable() -> io::Result<()> {
        disable_in_hkcu(&WINDOWS_STARTUP_KEYS, STARTUP_NAME)?;
        cleanup_legacy_hklm(STARTUP_NAME);
        Ok(())
    }
}

/// Registers Start with Windows in `HKCU` only, matching `Scripts/Uninstall.cmd`, and attempts best-effort cleanup of
/// any stray legacy `HKLM` entry.
pub fn enable_autostart(exe: &Path) -> io::Result<()> {
    #[cfg(windows)]
    {
        autostart::enable(exe)
    }
    #[cfg(not(windows))]
    {
        let _ = exe;
        Ok(())
    }
}

/// Removes Start with Windows from `HKCU`, plus best-effort cleanup of any stray legacy `HKLM` entry.
pub fn disable_autostart() -> io::Result<()> {
    #[cfg(windows)]
    {
        autostart::disable()
    }
    #[cfg(not(windows))]
    {
        Ok(())
    }
}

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

    #[test]
    fn classifies_second_instance_arguments() {
        let args = |parts: &[&str]| {
            parts
                .iter()
                .map(|part| (*part).to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            second_instance_action(&args(&["app.exe"])),
            SecondInstanceAction::FocusWindow
        );
        assert_eq!(
            second_instance_action(&args(&["app.exe", "--in-tray"])),
            SecondInstanceAction::StayInTray
        );
        assert_eq!(
            second_instance_action(&args(&["app.exe", "--other", "--in-tray"])),
            SecondInstanceAction::StayInTray
        );
        assert_eq!(
            second_instance_action(&args(&["--in-tray"])),
            SecondInstanceAction::FocusWindow
        );
        assert!(!has_in_tray_arg(&args(&["--in-tray"])));
        assert_eq!(
            second_instance_action(&args(&["app.exe", "--quit-for-publish=1234"])),
            SecondInstanceAction::QuitForPublish {
                target_pid: Some(1234)
            }
        );
        assert_eq!(
            second_instance_action(&args(&["app.exe", "--quit-for-publish=bad"])),
            SecondInstanceAction::QuitForPublish { target_pid: None }
        );
    }

    #[test]
    fn builds_startup_command_lines() {
        assert_eq!(
            startup_command(
                Path::new(r"D:\Apps\Fuzen\Terminal Control Center\TerminalControlCenter.exe"),
                &[IN_TRAY_ARG]
            ),
            r#""D:\Apps\Fuzen\Terminal Control Center\TerminalControlCenter.exe" --in-tray"#
        );
        assert_eq!(
            startup_command(Path::new(r"\\?\C:\Tools\app.exe"), &[IN_TRAY_ARG]),
            r#""C:\Tools\app.exe" --in-tray"#
        );
        assert_eq!(
            startup_command(Path::new(r"\\?\UNC\server\share\app.exe"), &[]),
            r#""\\server\share\app.exe""#
        );
    }

    #[cfg(windows)]
    #[test]
    fn writes_updates_and_removes_hkcu_autostart_values() {
        use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RegDeleteTreeW};

        use crate::registry::view::{LiveRegistry, RegistryView};
        use crate::registry::{Hive, KeyPath, Value};

        const TEST_ROOT: &str = r"Software\TerminalControlCenterAutostartTest";
        const TEST_KEYS: autostart::StartupKeys = autostart::StartupKeys {
            run: r"Software\TerminalControlCenterAutostartTest\Run",
            approved: r"Software\TerminalControlCenterAutostartTest\StartupApproved\Run",
        };
        const NAME: &str = "Terminal Control Center";

        struct Cleanup;
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let root = autostart::wide(TEST_ROOT);
                // SAFETY: `root` is NUL-terminated and strictly names this test's own HKCU key.
                unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, root.as_ptr()) };
            }
        }

        let _cleanup = Cleanup;
        let run_path = KeyPath::new(Hive::CurrentUser, TEST_KEYS.run);
        let approved_path = KeyPath::new(Hive::CurrentUser, TEST_KEYS.approved);

        // Removing when absent is harmless.
        autostart::disable_in_hkcu(&TEST_KEYS, NAME).unwrap();

        let first = Path::new(r"D:\First Folder\TerminalControlCenter.exe");
        autostart::enable_in_hkcu(&TEST_KEYS, NAME, first).unwrap();
        assert_eq!(
            LiveRegistry.value(&run_path, NAME).unwrap(),
            Some(Value::string(
                r#""D:\First Folder\TerminalControlCenter.exe" --in-tray"#
            ))
        );
        assert_eq!(
            LiveRegistry.value(&approved_path, NAME).unwrap(),
            Some(Value {
                kind: crate::registry::kind::BINARY,
                data: autostart::STARTUP_APPROVED_ENABLED.to_vec(),
            })
        );

        let second = Path::new(r"D:\Second\TerminalControlCenter.exe");
        autostart::enable_in_hkcu(&TEST_KEYS, NAME, second).unwrap();
        assert_eq!(
            LiveRegistry.value(&run_path, NAME).unwrap(),
            Some(Value::string(
                r#""D:\Second\TerminalControlCenter.exe" --in-tray"#
            ))
        );

        autostart::disable_in_hkcu(&TEST_KEYS, NAME).unwrap();
        assert_eq!(LiveRegistry.value(&run_path, NAME).unwrap(), None);
        assert_eq!(LiveRegistry.value(&approved_path, NAME).unwrap(), None);

        autostart::disable_in_hkcu(&TEST_KEYS, NAME).unwrap();
    }
}
