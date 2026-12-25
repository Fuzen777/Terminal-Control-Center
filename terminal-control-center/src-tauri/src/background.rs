//! The app in the background: the global shortcut that shows and hides the window, starting with Windows (in the
//! tray), and the notification when a run ends while the window is away. Settings → Background sets them.

use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_fuzen_notifications::{
    AppIdentity, Corner, FuzenNotificationsExt, NotificationInput, NotificationTarget,
    NotificationTone, OverlayConfig,
};
use tauri_plugin_global_shortcut::{
    Code, GlobalShortcutExt, Modifiers, Shortcut as Keys, ShortcutEvent, ShortcutState,
};
use tauri_plugin_notification::NotificationExt;
use tcc_core::background::{
    BackgroundSettings, RunEnding, Shortcut, ShortcutError, ShortcutKey, disable_autostart,
    enable_autostart, format_duration,
};
use tcc_core::runner::RunId;
use tcc_core::settings::{DesktopNotificationMode, NotificationCorner, NotificationSettings};

use crate::focus_main_window;
use crate::library::Library;

/// Sent when the shortcut shows the window: the UI focuses its search field and selects its text.
const FOCUS_SEARCH_EVENT: &str = "focus-search";

pub const APP_ID: &str = "terminal-control-center";
pub const APP_NAME: &str = "Terminal Control Center";
pub const APP_SHORT_NAME: &str = "TCC";
pub const OVERLAY_URL: &str = "index.html?window=fuzen-toasts";
pub const APP_ICON_SVG: &str = include_str!("../icons/source.svg");

pub fn app_identity() -> AppIdentity {
    AppIdentity {
        id: APP_ID.to_owned(),
        name: APP_NAME.to_owned(),
        short_name: Some(APP_SHORT_NAME.to_owned()),
        icon_svg: Some(APP_ICON_SVG.to_owned()),
    }
}

fn to_plugin_corner(corner: NotificationCorner) -> Corner {
    match corner {
        NotificationCorner::Br => Corner::Br,
        NotificationCorner::Tr => Corner::Tr,
        NotificationCorner::Bl => Corner::Bl,
        NotificationCorner::Tl => Corner::Tl,
    }
}

pub fn overlay_config(settings: &NotificationSettings) -> OverlayConfig {
    OverlayConfig {
        corner: to_plugin_corner(settings.corner),
        show_countdown: settings.show_countdown,
        sound: settings.sound,
        overlay_url: OVERLAY_URL.to_owned(),
        app: Some(app_identity()),
    }
}

/// Keeps the notifications plugin in sync with Settings → Notifications.
pub fn sync_notification_config(app: &AppHandle, settings: &NotificationSettings) {
    app.fuzen_set_notification_config(overlay_config(settings));
    if settings.desktop_mode != DesktopNotificationMode::Custom {
        app.fuzen_clear_notifications();
    }
}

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
    if settings.start_with_windows
        && !cfg!(debug_assertions)
        && let Ok(exe) = std::env::current_exe()
    {
        let _ = enable_autostart(&exe);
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
    library: State<'_, Library>,
    options: BackgroundSettings,
) -> Result<BackgroundSettings, String> {
    let previous = library.settings.get().background;
    let start_with_windows = options.start_with_windows && !cfg!(debug_assertions);
    if start_with_windows != previous.start_with_windows {
        let changed = if start_with_windows {
            let exe = std::env::current_exe().map_err(|error| error.to_string())?;
            enable_autostart(&exe)
        } else {
            disable_autostart()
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

/// A run ended: a notification says how (Custom Stacking or Windows Native), unless the window is in front,
/// the user stopped it, or that outcome's toggle is off.
pub fn run_ended(app: &AppHandle, run_id: Option<RunId>, title: &str, ending: Option<RunEnding>) {
    let Some(ending) = ending else {
        return;
    };
    if window_in_front(app) {
        return;
    }
    let settings = app
        .try_state::<Library>()
        .map(|library| library.settings.get().notifications)
        .unwrap_or_default();
    if settings.desktop_mode == DesktopNotificationMode::Off {
        return;
    }
    let (tone, body, enabled) = match ending {
        RunEnding::Succeeded { duration_ms } => (
            NotificationTone::Success,
            text::succeeded(&format_duration(duration_ms)),
            settings.notify_succeeded,
        ),
        RunEnding::Failed {
            exit_code,
            duration_ms,
        } => (
            NotificationTone::Error,
            text::failed(exit_code, &format_duration(duration_ms)),
            settings.notify_failed,
        ),
    };
    if !enabled {
        return;
    }
    let target_id = run_id.map(|id| format!("run:{}", id.0));
    dispatch_desktop_notification(app, settings.desktop_mode, tone, title, body, target_id);
}

fn dispatch_desktop_notification(
    app: &AppHandle,
    mode: DesktopNotificationMode,
    tone: NotificationTone,
    title: &str,
    body: String,
    target_id: Option<String>,
) {
    match mode {
        DesktopNotificationMode::Off => {}
        DesktopNotificationMode::Native => {
            let _ = app.notification().builder().title(title).body(&body).show();
        }
        DesktopNotificationMode::Custom => {
            let target = target_id.map(|id| NotificationTarget {
                id,
                label: "Runs".to_owned(),
            });
            let _ = app.fuzen_notify(NotificationInput {
                tone,
                title: title.to_owned(),
                message: Some(body),
                detail: None,
                coalesce_key: None,
                coalesce_scope: Default::default(),
                coalesced_title: None,
                coalesced_message: None,
                count: 1,
                ttl_ms: None,
                sticky: false,
                app: Some(app_identity()),
                target,
            });
        }
    }
}

/// Settings → Notifications.
#[tauri::command]
pub fn notification_options(library: State<'_, Library>) -> NotificationSettings {
    library.settings.get().notifications
}

/// Saves Settings → Notifications and updates the live overlay plugin right away.
#[tauri::command]
pub fn save_notification_options(
    app: AppHandle,
    library: State<'_, Library>,
    options: NotificationSettings,
) -> Result<NotificationSettings, String> {
    let saved = library
        .settings
        .update(|settings| {
            settings.notifications = options;
            settings.notifications
        })
        .map_err(|error| error.to_string())?;
    sync_notification_config(&app, &saved);
    Ok(saved)
}

/// Sends a sample notification using the active desktop mode (Settings → Notifications).
#[tauri::command]
pub fn send_test_notification(app: AppHandle, library: State<'_, Library>) {
    let settings = library.settings.get().notifications;
    let mode = if settings.desktop_mode == DesktopNotificationMode::Off {
        DesktopNotificationMode::Custom
    } else {
        settings.desktop_mode
    };
    dispatch_desktop_notification(
        &app,
        mode,
        NotificationTone::Success,
        "Test Notification",
        "Notifications are working.".to_owned(),
        None,
    );
}

fn window_in_front(app: &AppHandle) -> bool {
    app.get_webview_window("main").is_some_and(|window| {
        window.is_visible().unwrap_or(false)
            && !window.is_minimized().unwrap_or(true)
            && window.is_focused().unwrap_or(false)
    })
}
