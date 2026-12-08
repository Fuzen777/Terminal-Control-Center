//! The tray icon: where the app lives while its window is hidden. Its tooltip counts the runs in progress; its menu has
//! Show, one item per run in progress (which shows its tab), and Quit, which asks first while runs are in progress.

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons, MessageDialogKind};
use tcc_core::runner::{RunId, RunInfo, RunState};

use crate::focus_main_window;
use crate::runs::Runs;

const TRAY_ID: &str = "main";
const SHOW_ID: &str = "show";
const QUIT_ID: &str = "quit";
/// A run's item: this prefix, then its id.
const RUN_ID_PREFIX: &str = "run:";

/// Sent with a run's id when its tray item is picked: the UI shows its tab.
const SHOW_RUN_EVENT: &str = "show-run";

/// The tray's and the Quit question's text. The UI's lives in `src/strings.ts`; these are drawn by Windows, so they
/// live here.
mod text {
    pub const APP_NAME: &str = "Terminal Control Center";
    pub const SHOW: &str = "Show";
    pub const QUIT: &str = "Quit";

    pub fn tooltip(running: usize) -> String {
        match running {
            0 => APP_NAME.to_owned(),
            1 => format!("{APP_NAME} · 1 Run in Progress"),
            count => format!("{APP_NAME} · {count} Runs in Progress"),
        }
    }

    pub const QUIT_TITLE: &str = "Runs in Progress";
    pub const QUIT_CONFIRM: &str = "Stop Runs and Quit";
    pub const QUIT_CANCEL: &str = "Cancel";

    pub fn quit_message(titles: &[String]) -> String {
        let list = titles
            .iter()
            .map(|title| format!("• {title}"))
            .collect::<Vec<_>>()
            .join("\n");
        if titles.len() == 1 {
            format!("This run is still in progress. Quitting stops it.\n\n{list}")
        } else {
            format!(
                "These {} runs are still in progress. Quitting stops them.\n\n{list}",
                titles.len()
            )
        }
    }
}

/// Whether the tray icon is there, decided once at startup: without it, closing the window quits.
pub struct Tray {
    pub shown: bool,
}

fn runs_in_progress(app: &AppHandle) -> Vec<RunInfo> {
    app.try_state::<Runs>()
        .map(|runs| {
            runs.0
                .list()
                .into_iter()
                .filter(|run| run.state == RunState::Running)
                .collect()
        })
        .unwrap_or_default()
}

fn menu(app: &AppHandle, running: &[RunInfo]) -> tauri::Result<Menu<Wry>> {
    let menu = Menu::new(app)?;
    menu.append(&MenuItem::with_id(
        app,
        SHOW_ID,
        text::SHOW,
        true,
        None::<&str>,
    )?)?;
    if !running.is_empty() {
        menu.append(&PredefinedMenuItem::separator(app)?)?;
        for run in running {
            menu.append(&MenuItem::with_id(
                app,
                format!("{RUN_ID_PREFIX}{}", run.id.0),
                &run.title,
                true,
                None::<&str>,
            )?)?;
        }
    }
    menu.append(&PredefinedMenuItem::separator(app)?)?;
    menu.append(&MenuItem::with_id(
        app,
        QUIT_ID,
        text::QUIT,
        true,
        None::<&str>,
    )?)?;
    Ok(menu)
}

/// Adds the tray icon.
pub fn show(app: &AppHandle) -> tauri::Result<()> {
    let running = runs_in_progress(app);
    let mut tray = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip(text::tooltip(running.len()))
        .menu(&menu(app, &running)?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| on_menu_item(app, event.id().as_ref()))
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

fn on_menu_item(app: &AppHandle, id: &str) {
    match id {
        SHOW_ID => focus_main_window(app),
        QUIT_ID => quit(app),
        _ => {
            if let Some(run) = id
                .strip_prefix(RUN_ID_PREFIX)
                .and_then(|run| run.parse().ok())
            {
                focus_main_window(app);
                let _ = app.emit(SHOW_RUN_EVENT, RunId(run));
            }
        }
    }
}

/// Keeps the tooltip's count and the menu's runs current. On the main thread, where Windows' menus live.
pub fn runs_changed(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(tray) = handle.tray_by_id(TRAY_ID) else {
            return;
        };
        let running = runs_in_progress(&handle);
        let _ = tray.set_tooltip(Some(text::tooltip(running.len())));
        if let Ok(menu) = menu(&handle, &running) {
            let _ = tray.set_menu(Some(menu));
        }
    });
}

/// Quits, first asking while runs are in progress, naming them. Their processes end with them.
pub fn quit(app: &AppHandle) {
    let running = runs_in_progress(app);
    if running.is_empty() {
        app.exit(0);
        return;
    }
    focus_main_window(app);
    let titles: Vec<String> = running.into_iter().map(|run| run.title).collect();
    let handle = app.clone();
    app.dialog()
        .message(text::quit_message(&titles))
        .title(text::QUIT_TITLE)
        .kind(MessageDialogKind::Warning)
        .buttons(MessageDialogButtons::OkCancelCustom(
            text::QUIT_CONFIRM.to_owned(),
            text::QUIT_CANCEL.to_owned(),
        ))
        .show(move |confirmed| {
            if confirmed {
                if let Some(runs) = handle.try_state::<Runs>() {
                    runs.0.stop_all();
                }
                handle.exit(0);
            }
        });
}
