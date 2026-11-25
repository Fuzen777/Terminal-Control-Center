//! The tray icon: where the app lives while its window is hidden. A left click shows the window; the menu has Show and
//! Quit.

use tauri::AppHandle;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

use crate::focus_main_window;

const TRAY_ID: &str = "main";
const SHOW_ID: &str = "show";
const QUIT_ID: &str = "quit";

/// The tray's text. The UI's lives in `src/strings.ts`; these are drawn by Windows, so they live here.
mod text {
    pub const TOOLTIP: &str = "Terminal Control Center";
    pub const SHOW: &str = "Show";
    pub const QUIT: &str = "Quit";
}

/// Whether the tray icon is there, decided once at startup: without it, closing the window quits.
pub struct Tray {
    pub shown: bool,
}

/// Adds the tray icon.
pub fn show(app: &AppHandle) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, SHOW_ID, text::SHOW, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, QUIT_ID, text::QUIT, true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &PredefinedMenuItem::separator(app)?, &quit])?;
    let mut tray = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip(text::TOOLTIP)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            SHOW_ID => focus_main_window(app),
            QUIT_ID => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                focus_main_window(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}
