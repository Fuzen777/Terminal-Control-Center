//! The app in the background: the global shortcut that shows and hides the window, starting with Windows (in the
//! tray), and the notification when a run ends while the window is away. Settings → Background sets them.

use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt as _;
use tauri_plugin_global_shortcut::{
    Code, GlobalShortcutExt, Modifiers, Shortcut as Keys, ShortcutEvent, ShortcutState,
};
use tauri_plugin_notification::NotificationExt;
use tcc_core::background::{
    BackgroundSettings, RunEnding, Shortcut, ShortcutError, ShortcutKey, format_duration,
};

use crate::focus_main_window;
use crate::library::Library;

/// The argument Windows starts the app with at sign-in (Start with Windows), so it starts in the tray.
pub const IN_TRAY_ARG: &str = "--in-tray";

/// The name Windows lists among its startup apps.
pub const STARTUP_NAME: &str = "Terminal Control Center";

/// Sent when the shortcut shows the window: the UI focuses its search field and selects its text.
const FOCUS_SEARCH_EVENT: &str = "focus-search";

/// The notifications' text, which Windows draws.
mod text {
    pub fn succeeded(duration: &str) -> String {
        format!("Succeeded in {duration}")
    }

    pub fn failed(exit_code: Option<u32>, duration: &str) -> String {
        match exit_code {
            Some(code) => format!("Failed with exit code {code} after {duration}"),
            None => format!("Failed after {duration}"),
        }
    }
}

/// Whether Windows started the app at sign-in: its window then waits in the tray.
pub struct StartedInTray(pub bool);

/// Sets up what runs in the background once the settings are read: the shortcut if one is picked, and Start with
/// Windows' entry, written again so it follows the app if it moved.
pub fn start(app: &AppHandle, settings: &BackgroundSettings) {
    if let Some(shortcut) = settings.shortcut
        && let Some(keys) = keys(shortcut)
    {
        // Another app may have taken the keys since they were picked; Settings says so when they're picked again.
        let _ = app.global_shortcut().register(keys);
    }
    if settings.start_with_windows && !cfg!(debug_assertions) {
        let _ = app.autolaunch().enable();
    }
    let handle = app.clone();
    let _ = app
        .notification()
        .on_action(move |_| focus_main_window(&handle));
}

/// The keys Windows is asked for, or none for a shortcut that doesn't pass `Shortcut::check`.
fn keys(shortcut: Shortcut) -> Option<Keys> {
    let code = match shortcut.check().ok()? {
        ShortcutKey::Space => Code::Space,
        ShortcutKey::Letter(letter) => LETTERS[usize::from(letter)],
        ShortcutKey::Digit(digit) => DIGITS[usize::from(digit)],
        ShortcutKey::Function(number) => FUNCTION_KEYS[usize::from(number - 1)],
    };
    let mut modifiers = Modifiers::empty();
    modifiers.set(Modifiers::CONTROL, shortcut.ctrl);
    modifiers.set(Modifiers::ALT, shortcut.alt);
    modifiers.set(Modifiers::SHIFT, shortcut.shift);
    modifiers.set(Modifiers::SUPER, shortcut.win);
    Some(Keys::new(Some(modifiers), code))
}

const LETTERS: [Code; 26] = [
    Code::KeyA,
    Code::KeyB,
    Code::KeyC,
    Code::KeyD,
    Code::KeyE,
    Code::KeyF,
    Code::KeyG,
    Code::KeyH,
    Code::KeyI,
    Code::KeyJ,
    Code::KeyK,
    Code::KeyL,
    Code::KeyM,
    Code::KeyN,
    Code::KeyO,
    Code::KeyP,
    Code::KeyQ,
    Code::KeyR,
    Code::KeyS,
    Code::KeyT,
    Code::KeyU,
    Code::KeyV,
    Code::KeyW,
    Code::KeyX,
    Code::KeyY,
    Code::KeyZ,
];

const DIGITS: [Code; 10] = [
    Code::Digit0,
    Code::Digit1,
    Code::Digit2,
    Code::Digit3,
    Code::Digit4,
    Code::Digit5,
    Code::Digit6,
    Code::Digit7,
    Code::Digit8,
    Code::Digit9,
];

const FUNCTION_KEYS: [Code; 12] = [
    Code::F1,
    Code::F2,
    Code::F3,
    Code::F4,
    Code::F5,
    Code::F6,
    Code::F7,
    Code::F8,
    Code::F9,
    Code::F10,
    Code::F11,
    Code::F12,
];

/// Settings → Background.
#[tauri::command]
pub fn background_options(library: State<'_, Library>) -> BackgroundSettings {
    library.settings.get().background
}

/// Saves Start with Windows and whether the first run's steps are done, adding or removing the app's entry among
/// Windows' startup apps (release builds only). The shortcut is `change_shortcut`'s, so it is kept as saved.
#[tauri::command]
pub fn save_background_options(
    app: AppHandle,
    library: State<'_, Library>,
    options: BackgroundSettings,
) -> Result<BackgroundSettings, String> {
    let previous = library.settings.get().background;
    let start_with_windows = options.start_with_windows && !cfg!(debug_assertions);
    if start_with_windows != previous.start_with_windows {
        let startup = app.autolaunch();
        let changed = if start_with_windows {
            startup.enable()
        } else {
            startup.disable()
        };
        changed.map_err(|error| error.to_string())?;
    }
    library
        .settings
        .update(|settings| {
            settings.background.start_with_windows = start_with_windows;
            settings.background.setup_done = options.setup_done;
            settings.background
        })
        .map_err(|error| error.to_string())
}

/// Swaps the shortcut for another, or for none. When Windows won't give the new keys (another app has them), the old
/// shortcut stays.
#[tauri::command]
pub fn change_shortcut(
    app: AppHandle,
    library: State<'_, Library>,
    shortcut: Option<Shortcut>,
) -> Result<BackgroundSettings, ShortcutError> {
    let previous = library.settings.get().background.shortcut;
    if let Some(shortcut) = shortcut {
        shortcut.check()?;
    }
    if previous != shortcut {
        let shortcuts = app.global_shortcut();
        let previous_keys = previous.and_then(keys);
        if let Some(previous_keys) = previous_keys {
            let _ = shortcuts.unregister(previous_keys);
        }
        if let Some(keys) = shortcut.and_then(keys)
            && shortcuts.register(keys).is_err()
        {
            if let Some(previous_keys) = previous_keys {
                let _ = shortcuts.register(previous_keys);
            }
            return Err(ShortcutError::Taken);
        }
    }
    library
        .settings
        .update(|settings| {
            settings.background.shortcut = shortcut;
            settings.background
        })
        .map_err(|error| ShortcutError::NotSaved {
            detail: error.to_string(),
        })
}

/// The global shortcut plugin's handler: the window in front hides; otherwise it comes forward with its search focused.
pub fn on_shortcut(app: &AppHandle, _keys: &Keys, event: ShortcutEvent) {
    if event.state != ShortcutState::Pressed {
        return;
    }
    if window_in_front(app) {
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.hide();
        }
    } else {
        focus_main_window(app);
        let _ = app.emit(FOCUS_SEARCH_EVENT, ());
    }
}

/// A run ended: a Windows notification says how, unless the window is in front or the user stopped it.
pub fn run_ended(app: &AppHandle, title: &str, ending: Option<RunEnding>) {
    let Some(ending) = ending else {
        return;
    };
    if window_in_front(app) {
        return;
    }
    let body = match ending {
        RunEnding::Succeeded { duration_ms } => text::succeeded(&format_duration(duration_ms)),
        RunEnding::Failed {
            exit_code,
            duration_ms,
        } => text::failed(exit_code, &format_duration(duration_ms)),
    };
    let _ = app.notification().builder().title(title).body(body).show();
}

fn window_in_front(app: &AppHandle) -> bool {
    app.get_webview_window("main").is_some_and(|window| {
        window.is_visible().unwrap_or(false)
            && !window.is_minimized().unwrap_or(true)
            && window.is_focused().unwrap_or(false)
    })
}
