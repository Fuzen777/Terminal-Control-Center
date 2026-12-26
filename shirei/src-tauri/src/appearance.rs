//! Settings → Appearance: whether the app is light, dark, or follows Windows, its window backdrop (`Mica`, `Acrylic`,
//! or `Solid`), and its accent. The window takes the theme and backdrop here (`DWMWA_USE_IMMERSIVE_DARK_MODE`,
//! Mica/Acrylic DWM effects, frame redraw, and WebView2's preferred color scheme); the UI's colors follow on their own
//! (`data-theme`, `data-system-theme`, and `data-backdrop` in `src/theme.ts`), so they never wait on the WebView.

use std::sync::Mutex;

use shirei_core::appearance::{
    AppearanceSettings, ResolvedTheme, Theme, WindowBackdrop, effective_backdrop,
    should_follow_os_theme_change, windows_prefers_dark,
};
use shirei_core::windows_build::{
    supports_acrylic_backdrop, supports_mica_backdrop, windows_build,
};
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

use crate::library::Library;

/// Sent with the resolved Windows theme whenever it changes under `Theme::Auto` or resyncs on show.
pub const SYSTEM_THEME_CHANGED_EVENT: &str = "system-theme-changed";
/// Sent to the toast overlay window whenever Settings → Appearance changes.
pub const APPEARANCE_CHANGED_EVENT: &str = "appearance-changed";

/// Which Windows DWM backdrop effects this PC supports, and which one is currently applied to the main window.
pub(crate) struct Backdrop {
    supports_mica: bool,
    supports_acrylic: bool,
    active: Mutex<WindowBackdrop>,
}

impl Backdrop {
    /// Reads Windows' build number once at startup without probing DWM, so `Solid` never flashes Mica on launch.
    pub(crate) fn detect() -> Self {
        let build = windows_build();
        Self {
            supports_mica: supports_mica_backdrop(build),
            supports_acrylic: supports_acrylic_backdrop(build),
            active: Mutex::new(WindowBackdrop::Solid),
        }
    }

    pub(crate) fn supports_mica(&self) -> bool {
        self.supports_mica
    }

    pub(crate) fn supports_acrylic(&self) -> bool {
        self.supports_acrylic
    }

    pub(crate) fn active(&self) -> WindowBackdrop {
        *self
            .active
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Switches the main window's live DWM backdrop when it differs from `active`, clearing the previous effect first.
    pub(crate) fn apply(
        &self,
        window: &WebviewWindow,
        requested: WindowBackdrop,
        resolved_theme: ResolvedTheme,
    ) -> WindowBackdrop {
        let target = effective_backdrop(requested, self.supports_mica, self.supports_acrylic);
        let applied = {
            let mut active = self
                .active
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if *active == target {
                return *active;
            }
            match *active {
                WindowBackdrop::Solid => {}
                WindowBackdrop::Mica => {
                    let _ = window_vibrancy::clear_mica(window);
                }
                WindowBackdrop::Acrylic => {
                    let _ = window_vibrancy::clear_acrylic(window);
                }
            }
            set_dwm_dark_mode(window, resolved_theme.is_dark());
            let next = match target {
                WindowBackdrop::Solid => WindowBackdrop::Solid,
                WindowBackdrop::Mica => {
                    if window_vibrancy::apply_mica(window, Some(resolved_theme.is_dark())).is_ok() {
                        WindowBackdrop::Mica
                    } else {
                        let _ = window_vibrancy::clear_mica(window);
                        WindowBackdrop::Solid
                    }
                }
                WindowBackdrop::Acrylic => {
                    if window_vibrancy::apply_acrylic(window, None).is_ok() {
                        WindowBackdrop::Acrylic
                    } else {
                        let _ = window_vibrancy::clear_acrylic(window);
                        WindowBackdrop::Solid
                    }
                }
            };
            *active = next;
            next
        };
        refresh_window_frame(window);
        applied
    }
}

/// Tracks the last theme applied while visible and whether a switch happened while hidden in the tray.
#[derive(Default)]
pub(crate) struct ThemeSync(Mutex<ThemeSyncState>);

impl ThemeSync {
    pub(crate) fn record_applied(&self, resolved: ResolvedTheme, visible: bool) {
        let mut state = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        state.record_applied(resolved, visible);
    }

    pub(crate) fn needs_show_sync(
        &self,
        was_hidden_or_minimized: bool,
        resolved: ResolvedTheme,
    ) -> bool {
        let state = self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        state.needs_show_sync(was_hidden_or_minimized, resolved)
    }
}

#[derive(Debug, Default)]
struct ThemeSyncState {
    last_visible_theme: Option<ResolvedTheme>,
    pending_show_sync: bool,
}

impl ThemeSyncState {
    fn record_applied(&mut self, resolved: ResolvedTheme, visible: bool) {
        if visible {
            self.last_visible_theme = Some(resolved);
            self.pending_show_sync = false;
        } else {
            self.pending_show_sync = true;
        }
    }

    fn needs_show_sync(&self, was_hidden_or_minimized: bool, resolved: ResolvedTheme) -> bool {
        was_hidden_or_minimized
            || self.pending_show_sync
            || self.last_visible_theme != Some(resolved)
    }
}

/// Maps a Tauri window theme to `ResolvedTheme`.
pub fn resolved_from_tauri_theme(theme: tauri::Theme) -> ResolvedTheme {
    match theme {
        tauri::Theme::Dark => ResolvedTheme::Dark,
        _ => ResolvedTheme::Light,
    }
}

fn to_tauri_theme(theme: ResolvedTheme) -> tauri::Theme {
    match theme {
        ResolvedTheme::Dark => tauri::Theme::Dark,
        ResolvedTheme::Light => tauri::Theme::Light,
    }
}

/// Windows' current light or dark mode, falling back to `window.theme()` if the registry can't be read.
pub fn system_theme(window: Option<&WebviewWindow>) -> Option<ResolvedTheme> {
    windows_prefers_dark()
        .map(ResolvedTheme::from_dark)
        .or_else(|| {
            window
                .and_then(|window| window.theme().ok())
                .map(resolved_from_tauri_theme)
        })
}

/// Resolves the concrete light or dark theme for the window given the configured `Theme`.
pub fn resolve_window_theme(window: &WebviewWindow, configured: Theme) -> ResolvedTheme {
    match configured {
        Theme::Light => ResolvedTheme::Light,
        Theme::Dark => ResolvedTheme::Dark,
        Theme::Auto => system_theme(Some(window)).unwrap_or(ResolvedTheme::Light),
    }
}

/// Gives the window the theme: Light or Dark, or `None` for Windows' own, which it then follows as it changes.
pub fn apply_theme(window: &WebviewWindow, theme: Theme) -> tauri::Result<()> {
    window.set_theme(match theme {
        Theme::Auto => None,
        Theme::Light => Some(tauri::Theme::Light),
        Theme::Dark => Some(tauri::Theme::Dark),
    })
}

#[cfg(windows)]
fn set_dwm_dark_mode(window: &WebviewWindow, is_dark: bool) {
    use std::ffi::c_void;

    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{DWMWINDOWATTRIBUTE, DwmSetWindowAttribute};

    let Ok(raw_hwnd) = window.hwnd() else {
        return;
    };
    let hwnd = HWND(raw_hwnd.0);
    let attribute = if windows_build() > 18985 {
        DWMWINDOWATTRIBUTE(20)
    } else {
        DWMWINDOWATTRIBUTE(19)
    };
    let dark_mode: u32 = u32::from(is_dark);
    // SAFETY: `hwnd` is a valid window handle and `dark_mode` matches DWM's 4-byte BOOL attribute layout.
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            attribute,
            (&dark_mode as *const u32).cast::<c_void>(),
            size_of::<u32>() as u32,
        );
    }
}

#[cfg(not(windows))]
fn set_dwm_dark_mode(_window: &WebviewWindow, _is_dark: bool) {}

#[cfg(windows)]
fn refresh_window_frame(window: &WebviewWindow) {
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        DefWindowProcW, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER,
        SWP_NOSIZE, SWP_NOZORDER, SetWindowPos, WM_NCACTIVATE,
    };

    let Ok(raw_hwnd) = window.hwnd() else {
        return;
    };
    let hwnd = HWND(raw_hwnd.0);
    let is_focused = window.is_focused().unwrap_or(false);
    // SAFETY: toggling `WM_NCACTIVATE` through `DefWindowProcW` and calling `SetWindowPos` with `SWP_FRAMECHANGED`
    // matches what `tao` does on manual `set_theme` to force DWM to repaint the frame and active backdrop tint.
    unsafe {
        if is_focused {
            DefWindowProcW(hwnd, WM_NCACTIVATE, WPARAM(0), LPARAM(0));
            DefWindowProcW(hwnd, WM_NCACTIVATE, WPARAM(1), LPARAM(0));
        } else {
            DefWindowProcW(hwnd, WM_NCACTIVATE, WPARAM(1), LPARAM(0));
            DefWindowProcW(hwnd, WM_NCACTIVATE, WPARAM(0), LPARAM(0));
        }
        let _ = SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED
                | SWP_NOMOVE
                | SWP_NOSIZE
                | SWP_NOZORDER
                | SWP_NOACTIVATE
                | SWP_NOOWNERZORDER,
        );
    }
}

#[cfg(not(windows))]
fn refresh_window_frame(_window: &WebviewWindow) {}

/// Forces DWM dark mode, refreshes the active Mica or Acrylic backdrop tint, and triggers the non-client frame redraw
/// that `tao` skips on `WM_SETTINGCHANGE`.
fn sync_dwm_and_redraw(window: &WebviewWindow, is_dark: bool, active_backdrop: WindowBackdrop) {
    set_dwm_dark_mode(window, is_dark);
    match active_backdrop {
        WindowBackdrop::Mica => {
            let _ = window_vibrancy::apply_mica(window, Some(is_dark));
        }
        WindowBackdrop::Acrylic => {
            let _ = window_vibrancy::apply_acrylic(window, None);
        }
        WindowBackdrop::Solid => {}
    }
    refresh_window_frame(window);
}

/// When `tao` drifted while the window was hidden, bounce through `Some(resolved)` then back to `None` so both `tao`
/// and WebView2's `PreferredColorScheme` resync while staying in `Auto`.
fn resync_tao_auto_theme_if_drifted(window: &WebviewWindow, resolved: ResolvedTheme) {
    if window.theme().ok().map(resolved_from_tauri_theme) != Some(resolved) {
        let _ = window.set_theme(Some(to_tauri_theme(resolved)));
        let _ = window.set_theme(None);
    }
}

/// Applies the saved theme and backdrop at startup while the window is still hidden so frame, DWM backdrop, and
/// WebView match immediately.
pub(crate) fn sync_startup_theme(
    window: &WebviewWindow,
    appearance: &AppearanceSettings,
    backdrop: &Backdrop,
    visible_on_start: bool,
    sync: &ThemeSync,
) {
    let _ = apply_theme(window, appearance.theme);
    let resolved = resolve_window_theme(window, appearance.theme);
    let applied = backdrop.apply(window, appearance.backdrop, resolved);
    sync_dwm_and_redraw(window, resolved.is_dark(), applied);
    sync.record_applied(resolved, visible_on_start);
}

/// Handles `WindowEvent::ThemeChanged` on the main window when `Theme::Auto` is active.
pub(crate) fn handle_os_theme_changed(
    app: &AppHandle,
    window: &WebviewWindow,
    new_theme: tauri::Theme,
    backdrop: &Backdrop,
) {
    let (Some(library), Some(sync)) = (app.try_state::<Library>(), app.try_state::<ThemeSync>())
    else {
        return;
    };
    let configured = library.settings.get().appearance.theme;
    if !should_follow_os_theme_change(configured) {
        return;
    }
    let resolved = resolved_from_tauri_theme(new_theme);
    let visible = window.is_visible().unwrap_or(false) && !window.is_minimized().unwrap_or(false);
    // Record before Win32 calls so any re-entrant focus event sees the up-to-date state.
    sync.record_applied(resolved, visible);
    sync_dwm_and_redraw(window, resolved.is_dark(), backdrop.active());
    let _ = app.emit(SYSTEM_THEME_CHANGED_EVENT, resolved);
}

/// Resyncs DWM, active backdrop, WebView2, and the UI when returning from the tray or restoring from minimized.
pub(crate) fn sync_window_on_show(
    app: &AppHandle,
    window: &WebviewWindow,
    was_hidden_or_minimized: bool,
    backdrop: &Backdrop,
) {
    let (Some(library), Some(sync)) = (app.try_state::<Library>(), app.try_state::<ThemeSync>())
    else {
        return;
    };
    let configured = library.settings.get().appearance.theme;
    let resolved = resolve_window_theme(window, configured);
    if !sync.needs_show_sync(was_hidden_or_minimized, resolved) {
        return;
    }
    // Record before Win32 calls to avoid re-entrancy loops.
    sync.record_applied(resolved, true);
    if configured == Theme::Auto {
        resync_tao_auto_theme_if_drifted(window, resolved);
    }
    sync_dwm_and_redraw(window, resolved.is_dark(), backdrop.active());
    if let Some(sys) = system_theme(Some(window)) {
        let _ = app.emit(SYSTEM_THEME_CHANGED_EVENT, sys);
    }
}

/// Settings → Appearance.
#[tauri::command]
pub fn appearance_options(library: State<'_, Library>) -> AppearanceSettings {
    library.settings.get().appearance
}

/// Saves Settings → Appearance and gives the window the theme and backdrop right away.
#[tauri::command]
pub fn save_appearance_options(
    app: AppHandle,
    library: State<'_, Library>,
    backdrop: State<'_, Backdrop>,
    sync: State<'_, ThemeSync>,
    options: AppearanceSettings,
) -> Result<AppearanceSettings, String> {
    let mut options = options.checked();
    library
        .settings
        .update(|settings| settings.appearance = options.clone())
        .map_err(|error| error.to_string())?;
    if let Some(window) = app.get_webview_window("main") {
        apply_theme(&window, options.theme).map_err(|error| error.to_string())?;
        let resolved = resolve_window_theme(&window, options.theme);
        let applied = backdrop.apply(&window, options.backdrop, resolved);
        if applied != options.backdrop {
            options.backdrop = applied;
            library
                .settings
                .update(|settings| settings.appearance.backdrop = applied)
                .map_err(|error| error.to_string())?;
        }
        let visible = window.is_visible().unwrap_or(false);
        sync.record_applied(resolved, visible);
        sync_dwm_and_redraw(&window, resolved.is_dark(), applied);
        if let Some(sys) = system_theme(Some(&window)) {
            let _ = app.emit(SYSTEM_THEME_CHANGED_EVENT, sys);
        }
    }
    if let Some(overlay) = app.get_webview_window(tauri_plugin_fuzen_notifications::OVERLAY_LABEL) {
        let _ = apply_theme(&overlay, options.theme);
        let _ = overlay.emit(APPEARANCE_CHANGED_EVENT, &options);
    }
    Ok(options)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_sync_state_tracks_visible_and_hidden_switches() {
        let mut state = ThemeSyncState::default();
        assert!(state.needs_show_sync(false, ResolvedTheme::Dark));

        state.record_applied(ResolvedTheme::Dark, true);
        assert!(!state.needs_show_sync(false, ResolvedTheme::Dark));
        assert!(state.needs_show_sync(true, ResolvedTheme::Dark));
        assert!(state.needs_show_sync(false, ResolvedTheme::Light));

        state.record_applied(ResolvedTheme::Light, false);
        assert!(state.needs_show_sync(false, ResolvedTheme::Light));
        assert!(state.needs_show_sync(false, ResolvedTheme::Dark));

        state.record_applied(ResolvedTheme::Light, true);
        assert!(!state.needs_show_sync(false, ResolvedTheme::Light));
    }
}
