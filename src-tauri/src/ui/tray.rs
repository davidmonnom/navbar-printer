//! Tray icon: left click opens the last-ticket popover, right click (or any
//! click on Linux, where trays only support menus) shows the menu.

use std::sync::Mutex;

use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, Wry,
};

use super::{popover, window};
use crate::printer::{simulation::Fault, Printer, Status};

/// Menu id prefix of the "Simulate" entries; `simulate:none` stops.
const SIMULATE: &str = "simulate:";

/// Menu entries updated with the printer status.
struct StatusItems {
    /// Disabled entry showing the printer status.
    status: MenuItem<Wry>,
    /// "Simulate" entries: `None` is "Working normally".
    simulate: Vec<(Option<Fault>, CheckMenuItem<Wry>)>,
}

struct TrayMenu(Mutex<StatusItems>);

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let status = MenuItem::with_id(app, "status", "Starting…", false, None::<&str>)?;
    let simulate: Vec<(Option<Fault>, CheckMenuItem<Wry>)> = std::iter::once(None)
        .chain(Fault::ALL.map(Some))
        .map(|fault| {
            let (id, label) = fault.map_or(("none", "Working normally"), |f| (f.id(), f.label()));
            let item = CheckMenuItem::with_id(
                app,
                format!("{SIMULATE}{id}"),
                label,
                true,
                fault.is_none(),
                None::<&str>,
            )?;
            Ok((fault, item))
        })
        .collect::<tauri::Result<_>>()?;
    let simulate_menu = Submenu::with_items(
        app,
        "Simulate a Problem",
        true,
        &simulate
            .iter()
            .map(|(_, item)| item as &dyn tauri::menu::IsMenuItem<Wry>)
            .collect::<Vec<_>>(),
    )?;
    let menu = Menu::with_items(
        app,
        &[
            &status,
            &PredefinedMenuItem::separator(app)?,
            &simulate_menu,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "last", "Show Last Ticket", true, None::<&str>)?,
            &MenuItem::with_id(app, "open", "Open Navbar Printer", true, None::<&str>)?,
            &MenuItem::with_id(app, "update", "Check for Updates…", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "quit", "Quit Navbar Printer", true, None::<&str>)?,
        ],
    )?;
    app.manage(TrayMenu(Mutex::new(StatusItems { status, simulate })));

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
            "update" => window::check_for_updates(app),
            "quit" => app.exit(0),
            id => {
                if let Some(id) = id.strip_prefix(SIMULATE) {
                    let fault = Fault::ALL.into_iter().find(|f| f.id() == id);
                    Printer::simulate(app, fault);
                }
            }
        })
        .build(app)?;
    Ok(())
}

/// Reflect the printer status in the tray menu.
pub fn show_status(app: &AppHandle, status: &Status) {
    let label = match (status.online, &status.error, status.simulation) {
        (true, _, Some(fault)) => format!("Simulating: {}", fault.label()),
        (true, _, None) => "Printer is on".into(),
        (false, Some(_), _) => "Printer could not start".into(),
        (false, None, _) => "Printer is off".into(),
    };
    let Some(menu) = app.try_state::<TrayMenu>() else {
        return;
    };
    let items = menu.0.lock().unwrap_or_else(|e| e.into_inner());
    let _ = items.status.set_text(label);
    for (fault, item) in &items.simulate {
        let _ = item.set_checked(*fault == status.simulation);
    }
}
