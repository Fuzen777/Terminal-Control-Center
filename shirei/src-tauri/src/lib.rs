//! The Tauri app: the window, the plugins, and the commands that expose `shirei_core` to the UI.

mod appearance;
mod background;
mod config;
mod entries;
mod icons;
mod library;
mod registry;
mod runs;
mod shell;
mod tray;
mod virtual_folders;

use std::fs;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use shirei_core::app_info::AppInfo;
use shirei_core::config::ConfigStore;
use shirei_core::database::Database;
use shirei_core::history::{History, HistoryRecorder};
use shirei_core::icons::IconCache;
use shirei_core::index::Index;
use shirei_core::registry::apply::RegistryFiles;
use shirei_core::registry::view::LiveRegistry;
use shirei_core::runner::RunManager;
use shirei_core::settings::{SettingsStore, WhatsNewSettings};
use shirei_core::windows_build::windows_build;
use tauri::{AppHandle, Manager, RunEvent, State, WebviewWindow, WindowEvent};
use tauri_plugin_fuzen_notifications::FuzenNotificationsExt;
use tauri_plugin_window_state::StateFlags;

/// How long the hidden main window waits for the UI to show it before showing itself, so a UI that fails to start
/// still leaves a window on screen.
const SHOW_WINDOW_FALLBACK_DELAY: Duration = Duration::from_secs(3);

#[tauri::command]
fn app_info(
    app: AppHandle,
    backdrop: State<'_, appearance::Backdrop>,
    started_in_tray: State<'_, background::StartedInTray>,
) -> AppInfo {
    AppInfo {
        version: app.package_info().version.to_string(),
        supports_mica_backdrop: backdrop.supports_mica(),
        supports_acrylic_backdrop: backdrop.supports_acrylic(),
        windows_build: windows_build(),
        started_in_tray: started_in_tray.0,
        data_folder: app
            .path()
            .app_local_data_dir()
            .map(|folder| folder.display().to_string())
            .unwrap_or_default(),
        system_theme: appearance::system_theme(app.get_webview_window("main").as_ref()),
    }
}

/// Settings → About: What's New dialog state.
#[tauri::command]
fn whats_new_options(library: State<'_, library::Library>) -> WhatsNewSettings {
    library.settings.get().whats_new
}

/// Saves Settings → About's What's New state.
#[tauri::command]
fn save_whats_new_options(
    library: State<'_, library::Library>,
    options: WhatsNewSettings,
) -> Result<WhatsNewSettings, String> {
    library
        .settings
        .update(|settings| {
            settings.whats_new = options.clone();
            settings.whats_new.clone()
        })
        .map_err(|error| error.to_string())
}

/// Shows the data folder, its `settings.json` selected (`shell::show_in_folder`), for Settings → About.
#[tauri::command]
async fn open_data_folder(app: AppHandle) -> Result<(), String> {
    let folder = app
        .path()
        .app_local_data_dir()
        .map_err(|error| error.to_string())?;
    shell::in_background(
        move || {
            shell::show_in_folder(&folder.join("settings.json")).map_err(|error| error.to_string())
        },
        |failure| failure,
    )
    .await
}

/// Brings the main window to the front: for a second launch of the app, the tray icon, the shortcut or a notification.
fn focus_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let was_hidden_or_minimized =
            !window.is_visible().unwrap_or(false) || window.is_minimized().unwrap_or(false);
        // Best effort: a window that can't be restored or focused is still the one already open.
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        if let Some(backdrop) = app.try_state::<appearance::Backdrop>() {
            appearance::sync_window_on_show(app, &window, was_hidden_or_minimized, &backdrop);
        }
    }
}

/// The window starts hidden (tauri.conf.json) and the UI shows it after its first paint, so it never flashes white.
/// This shows it anyway if the UI hasn't after a few seconds.
fn show_main_window_if_still_hidden(window: WebviewWindow) {
    thread::spawn(move || {
        thread::sleep(SHOW_WINDOW_FALLBACK_DELAY);
        if !window.is_visible().unwrap_or(true) {
            let _ = window.show();
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // First, as the plugin requires: a second launch focuses the running window instead of opening another copy,
        // unless it was launched with `--in-tray` (e.g. a duplicate startup launch) or `--quit-for-publish`.
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            match shirei_core::background::second_instance_action(&args) {
                shirei_core::background::SecondInstanceAction::QuitForPublish { target_pid } => {
                    if target_pid == Some(std::process::id())
                        && app.try_state::<runs::Runs>().is_some_and(|runs| {
                            runs.0.list().iter().all(|run| run.ended_at.is_some())
                        })
                    {
                        app.exit(0);
                    }
                }
                shirei_core::background::SecondInstanceAction::StayInTray => {}
                shirei_core::background::SecondInstanceAction::FocusWindow => {
                    focus_main_window(app)
                }
            }
        }))
        // Visibility is left out: the window stays hidden until the UI has painted.
        .plugin(
            tauri_plugin_window_state::Builder::new()
                .with_state_flags(StateFlags::SIZE | StateFlags::POSITION | StateFlags::MAXIMIZED)
                .with_denylist(&[tauri_plugin_fuzen_notifications::OVERLAY_LABEL])
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        // The shortcut that shows the window, registered once the settings are read (background::start).
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(background::on_shortcut)
                .build(),
        )
        .plugin(tauri_plugin_notification::init())
        // Windows' Snap Layouts over the title bar's Maximize, which `@fuzen/ui` draws.
        .plugin(tauri_plugin_fuzen_title_bar::init())
        // Zero-daemon coordinated desktop toast overlay (`@fuzen/ui/tauri/react`).
        .plugin(
            tauri_plugin_fuzen_notifications::Builder::new()
                .overlay_url(background::OVERLAY_URL)
                .app_identity(background::app_identity())
                .build(),
        )
        .register_uri_scheme_protocol("shirei-icon", |ctx, request| {
            icons::handle_protocol(ctx.app_handle(), request.uri().path())
        })
        .setup(|app| {
            let args: Vec<String> = std::env::args().collect();
            // A publish request can race with the original process exiting.
            if matches!(
                shirei_core::background::second_instance_action(&args),
                shirei_core::background::SecondInstanceAction::QuitForPublish { .. }
            ) {
                app.handle().exit(0);
                return Ok(());
            }
            // Without a tray icon the window could never come back once hidden, so closing it then quits (below).
            let tray_shown = tray::show(app.handle()).is_ok();
            app.manage(tray::Tray { shown: tray_shown });
            // Managed before Backdrop and Library so `app_info` can never race and read `false`.
            let started_in_tray = tray_shown && shirei_core::background::has_in_tray_arg(&args);
            app.manage(background::StartedInTray(started_in_tray));
            let window = app
                .get_webview_window("main")
                .expect("tauri.conf.json defines the main window");
            app.manage(appearance::Backdrop::detect());
            let data_folder = app.path().app_local_data_dir()?;
            fs::create_dir_all(&data_folder)?;
            let aumid = app.config().identifier.clone();
            tauri_plugin_fuzen_notifications::aumid::set_process_aumid(&aumid);
            let _ = tauri_plugin_fuzen_notifications::aumid::register_windows_aumid(
                &aumid,
                background::APP_NAME,
                &data_folder.join("notification-icon.png"),
                include_bytes!("../icons/128x128.png"),
                background::APP_NAME,
            );
            let database = Arc::new(Database::open(&data_folder.join("shirei.db"))?);
            let history = Arc::new(History::open(database.clone())?);
            // Every run of an entry is recorded before the UI hears of it.
            app.manage(runs::Runs(
                RunManager::new(Arc::new(HistoryRecorder::new(
                    history.clone(),
                    Arc::new(runs::RunEvents(app.handle().clone())),
                ))),
                Arc::new(registry::WindowRunEvents(app.handle().clone())),
            ));
            app.manage(registry::Registry(Arc::new(RegistryFiles::new(
                database.clone(),
                Arc::new(LiveRegistry),
                data_folder.join("undo"),
                Arc::new(registry::RegistryEvents(app.handle().clone())),
            )?)));
            let icon_cache = Arc::new(IconCache::new(data_folder.join("icons")));
            app.manage(icons::Icons(icon_cache.clone()));
            let library = library::Library::new(
                Arc::new(SettingsStore::open(data_folder.join("settings.json"))?),
                Arc::new(Index::new(
                    database,
                    icon_cache,
                    Arc::new(library::IndexEvents(app.handle().clone())),
                )),
                history,
                Arc::new(ConfigStore::new(
                    &data_folder,
                    Arc::new(library::ConfigEvents(app.handle().clone())),
                )),
            );
            library.start_watching();
            library.refresh_all_in_background();
            let startup_settings = library.settings.get();
            background::start(app.handle(), &startup_settings.background);
            background::sync_notification_config(app.handle(), &startup_settings.notifications);
            // The saved theme and backdrop, while the window is still hidden, so its title bar, DWM backdrop and the
            // WebView match from the first frame. A window left in Windows' theme is still usable, so a failure doesn't
            // stop the app.
            app.manage(appearance::ThemeSync::default());
            let saved_appearance = library.settings.get().appearance;
            appearance::sync_startup_theme(
                &window,
                &saved_appearance,
                &app.state::<appearance::Backdrop>(),
                !started_in_tray,
                &app.state::<appearance::ThemeSync>(),
            );
            app.manage(library);
            if !started_in_tray {
                show_main_window_if_still_hidden(window);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            match event {
                // Closing the window hides it: the app keeps running in the tray, with its runs. Quit is in the tray's
                // menu.
                WindowEvent::CloseRequested { api, .. } => {
                    if window.state::<tray::Tray>().shown {
                        api.prevent_close();
                        let _ = window.hide();
                    }
                }
                WindowEvent::ThemeChanged(new_theme) => {
                    let app = window.app_handle();
                    if let (Some(webview), Some(backdrop)) = (
                        app.get_webview_window("main"),
                        app.try_state::<appearance::Backdrop>(),
                    ) {
                        appearance::handle_os_theme_changed(app, &webview, *new_theme, &backdrop);
                    }
                }
                WindowEvent::Focused(true) => {
                    let app = window.app_handle();
                    if let (Some(webview), Some(backdrop)) = (
                        app.get_webview_window("main"),
                        app.try_state::<appearance::Backdrop>(),
                    ) {
                        appearance::sync_window_on_show(app, &webview, false, &backdrop);
                    }
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            app_info,
            open_data_folder,
            whats_new_options,
            save_whats_new_options,
            runs::list_runs,
            runs::run_command_line,
            runs::attach_run,
            runs::detach_run,
            runs::write_run,
            runs::resize_run,
            runs::stop_run,
            runs::restart_run,
            runs::close_run,
            runs::runs_options,
            runs::save_runs_options,
            library::list_roots,
            library::add_root,
            library::update_root,
            library::remove_root,
            library::list_entries,
            library::rescan_roots,
            library::sources,
            library::set_source,
            entries::run_entry,
            entries::entry_details,
            entries::command_line,
            entries::open_in_editor,
            entries::reveal_in_folder,
            entries::registry_undo_conflicts,
            entries::undo_registry,
            config::set_entry_setting,
            config::save_preset,
            config::remove_preset,
            config::save_command,
            config::remove_command,
            config::ignore_globs,
            config::set_ignore_globs,
            config::orphaned_entries,
            config::relink_entry,
            config::remove_entry_settings,
            config::set_config_location,
            config::config_errors,
            background::background_options,
            background::save_background_options,
            background::change_shortcut,
            background::notification_options,
            background::save_notification_options,
            background::send_test_notification,
            appearance::appearance_options,
            appearance::save_appearance_options,
            virtual_folders::list_virtual_folders,
            virtual_folders::create_virtual_folder,
            virtual_folders::update_virtual_folder,
            virtual_folders::rename_virtual_folder,
            virtual_folders::delete_virtual_folder,
            virtual_folders::set_virtual_folder_entry,
            icons::set_entry_icon,
            icons::set_folder_icon,
            icons::set_virtual_folder_icon,
            icons::import_icon_image,
            icons::extract_app_icon,
            icons::list_cached_icons,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            // Runs end with the app in any case, as their jobs close; stopping them first is the orderly way.
            if let RunEvent::Exit = event {
                app.fuzen_clear_notifications();
                if let Some(runs) = app.try_state::<runs::Runs>() {
                    runs.0.stop_all();
                }
            }
        });
}
