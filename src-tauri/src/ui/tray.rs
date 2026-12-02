//! Tray icon: left click opens the last-ticket popover, right click (or any
//! click on Linux, where trays only support menus) shows the menu.

use std::sync::Mutex;

use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, Wry,
};

use super::{popover, window};
use crate::printer::Status;

/// The disabled menu entry showing the printer status.
struct StatusItem(Mutex<MenuItem<Wry>>);

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let status = MenuItem::with_id(app, "status", "Starting…", false, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &status,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "last", "Show Last Ticket", true, None::<&str>)?,
            &MenuItem::with_id(app, "open", "Open Navbar Printer", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "quit", "Quit Navbar Printer", true, None::<&str>)?,
        ],
    )?;
    app.manage(StatusItem(Mutex::new(status)));

    let icon = tauri::image::Image::from_bytes(include_bytes!("../../icons/tray.png"))?;
    TrayIconBuilder::with_id("main")
        .icon_templated(icon)
        .tooltip("Navbar Printer")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            let app = tray.app_handle();
            if let TrayIconEvent::Click {
                button,
                button_state,
                rect,
                ..
            } = event
            {
                // Remember where the icon is to open the popover under it.
                popover::set_tray_rect(app, rect);
                if button == MouseButton::Left && button_state == MouseButtonState::Up {
                    popover::toggle(app);
                }
            }
        })
        .on_menu_event(|app, event| match event.id().as_ref() {
            "last" => popover::toggle(app),
            "open" => window::show(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}

/// Reflect the printer status in the tray menu.
pub fn show_status(app: &AppHandle, status: &Status) {
    let label = match (status.online, &status.error) {
        (true, _) => "Printer is on",
        (false, Some(_)) => "Printer could not start",
        (false, None) => "Printer is off",
    };
    if let Some(item) = app.try_state::<StatusItem>() {
        let _ = item
            .0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .set_text(label);
    }
}
