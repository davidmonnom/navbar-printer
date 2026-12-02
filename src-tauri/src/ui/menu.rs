//! macOS app menu. ⌘Q closes the window instead of quitting, so the printer
//! keeps running in the tray; quitting for real is an explicit menu entry.

use tauri::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu},
    AppHandle, Wry,
};

const CLOSE_WINDOW: &str = "close-window";
const QUIT: &str = "quit-app";
const CHECK_UPDATES: &str = "check-updates";

pub fn create(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let sep = || PredefinedMenuItem::separator(app);
    let app_menu = Submenu::with_items(
        app,
        "Navbar Printer",
        true,
        &[
            &PredefinedMenuItem::about(app, Some("About Navbar Printer"), None)?,
            &MenuItem::with_id(app, CHECK_UPDATES, "Check for Updates…", true, None::<&str>)?,
            &sep()?,
            &PredefinedMenuItem::hide(app, None)?,
            &PredefinedMenuItem::hide_others(app, None)?,
            &PredefinedMenuItem::show_all(app, None)?,
            &sep()?,
            &MenuItem::with_id(app, CLOSE_WINDOW, "Close Window", true, Some("CmdOrCtrl+Q"))?,
            &MenuItem::with_id(app, QUIT, "Quit Navbar Printer", true, None::<&str>)?,
        ],
    )?;
    let edit_menu = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &sep()?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
        ],
    )?;
    let window_menu = Submenu::with_items(
        app,
        "Window",
        true,
        &[
            &PredefinedMenuItem::minimize(app, None)?,
            &PredefinedMenuItem::close_window(app, None)?,
        ],
    )?;
    Menu::with_items(app, &[&app_menu, &edit_menu, &window_menu])
}

pub fn on_event(app: &AppHandle, event: &MenuEvent) {
    match event.id().as_ref() {
        CLOSE_WINDOW => super::window::hide(app),
        QUIT => app.exit(0),
        CHECK_UPDATES => super::window::check_for_updates(app),
        _ => {}
    }
}
