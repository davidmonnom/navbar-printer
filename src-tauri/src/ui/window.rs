//! The main window. Closing it only hides it: the printer keeps running in
//! the tray until the user picks "Quit".

use tauri::{AppHandle, Manager};

pub const MAIN: &str = "main";

pub fn show(app: &AppHandle) {
    super::popover::hide(app);
    // Bring the Dock icon and app menu back while the window is open.
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
    if let Some(window) = app.get_webview_window(MAIN) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// "Check for Updates…" menu entries: the answer shows in the main window.
pub fn check_for_updates(app: &AppHandle) {
    show(app);
    let app = app.clone();
    tauri::async_runtime::spawn(async move { crate::updater::check(&app, true).await });
}

pub fn hide(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN) {
        let _ = window.hide();
    }
    // Tray-only app while the window is closed: no Dock icon.
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
}
