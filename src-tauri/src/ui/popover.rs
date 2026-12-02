//! Small window under the tray icon showing the last printed ticket.
//!
//! On macOS it is turned into a non-activating `NSPanel` (see [`macos`]) so
//! it opens like a native menu bar extra, including above full-screen apps.

use std::{
    sync::Mutex,
    time::{Duration, Instant},
};

use tauri::{
    AppHandle, LogicalPosition, Manager, Monitor, Rect, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

pub const POPOVER: &str = "popover";
const SIZE: (f64, f64) = (380.0, 580.0);
/// A tray click first blurs (and hides) an open popover; ignore the click
/// that follows within this delay instead of reopening it.
const REOPEN_GUARD: Duration = Duration::from_millis(300);
/// Gap between the popover and the menu bar or the screen edge, in points.
const MARGIN: f64 = 6.0;

#[derive(Default)]
struct PopoverState {
    /// When the popover last hid itself because it lost focus.
    hidden_at: Mutex<Option<Instant>>,
    /// Where the tray icon is, in physical pixels of its screen.
    tray: Mutex<Option<Rect>>,
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    app.manage(PopoverState::default());
    let window = WebviewWindowBuilder::new(app, POPOVER, WebviewUrl::App("popover.html".into()))
        .title("Last ticket")
        .inner_size(SIZE.0, SIZE.1)
        .resizable(false)
        .decorations(false)
        .transparent(true)
        .shadow(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible_on_all_workspaces(true)
        .visible(false)
        .build()?;
    #[cfg(target_os = "macos")]
    macos::into_panel(&window)?;
    #[cfg(not(target_os = "macos"))]
    let _ = window;
    Ok(())
}

/// Remember where the tray icon is, to open the popover under it.
pub fn set_tray_rect(app: &AppHandle, rect: Rect) {
    *lock(&app.state::<PopoverState>().tray) = Some(rect);
}

/// Show or hide the popover, under the tray icon when its place is known.
pub fn toggle(app: &AppHandle) {
    let Some(window) = app.get_webview_window(POPOVER) else {
        return;
    };
    if window.is_visible().unwrap_or(false) {
        hide(app);
        return;
    }
    let state = app.state::<PopoverState>();
    let recently_hidden = lock(&state.hidden_at).is_some_and(|t| t.elapsed() < REOPEN_GUARD);
    if recently_hidden {
        return;
    }
    place(app, &window);
    show(app, &window);
}

pub fn hide(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    macos::hide(app);
    #[cfg(not(target_os = "macos"))]
    if let Some(window) = app.get_webview_window(POPOVER) {
        let _ = window.hide();
    }
}

/// Call when the popover loses focus: it closes like a native menu.
pub fn on_blur(app: &AppHandle) {
    hide(app);
    *lock(&app.state::<PopoverState>().hidden_at) = Some(Instant::now());
}

fn show(app: &AppHandle, window: &WebviewWindow) {
    #[cfg(target_os = "macos")]
    {
        let _ = window;
        macos::show(app);
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = app;
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Put the popover under the tray icon, kept inside the icon's screen; or in
/// the top-right corner of the main screen when the icon's place is unknown.
///
/// Done by hand in logical points: with several screens of different scales,
/// mixing their physical pixels puts the window off-screen.
fn place(app: &AppHandle, window: &WebviewWindow) {
    let monitors = app.available_monitors().unwrap_or_default();
    let tray = *lock(&app.state::<PopoverState>().tray);
    let anchored = tray.and_then(|rect| {
        let (x, y) = physical(rect.position.to_physical::<f64>(1.0));
        let (w, h) = physical(rect.size.to_physical::<f64>(1.0));
        let monitor = monitors
            .iter()
            .find(|m| contains(m, x + w / 2.0, y + h / 2.0))?;
        let scale = monitor.scale_factor();
        Some((monitor, (x + w / 2.0) / scale, (y + h) / scale + MARGIN))
    });
    let Some((monitor, center_x, top)) = anchored.or_else(|| {
        let monitor = app.primary_monitor().ok().flatten()?;
        let (left, top, width, _) = logical_bounds(&monitor);
        let center_x = left + width - SIZE.0 / 2.0 - MARGIN;
        // Leave room for the menu bar.
        Some((
            monitors.iter().find(|m| m.name() == monitor.name())?,
            center_x,
            top + 30.0,
        ))
    }) else {
        return;
    };

    let (left, _, width, _) = logical_bounds(monitor);
    let x = (center_x - SIZE.0 / 2.0).clamp(left + MARGIN, left + width - SIZE.0 - MARGIN);
    if let Err(e) = window.set_position(LogicalPosition::new(x, top)) {
        log::warn!("popover: could not place the window: {e}");
    }
}

/// A monitor's bounds in logical points: (left, top, width, height).
fn logical_bounds(monitor: &Monitor) -> (f64, f64, f64, f64) {
    let scale = monitor.scale_factor();
    let (pos, size) = (monitor.position(), monitor.size());
    (
        f64::from(pos.x) / scale,
        f64::from(pos.y) / scale,
        f64::from(size.width) / scale,
        f64::from(size.height) / scale,
    )
}

/// Whether a point, in physical pixels of the monitor's own scale, is on it.
fn contains(monitor: &Monitor, x: f64, y: f64) -> bool {
    let (pos, size) = (monitor.position(), monitor.size());
    let (left, top) = (f64::from(pos.x), f64::from(pos.y));
    (left..left + f64::from(size.width)).contains(&x)
        && (top..top + f64::from(size.height)).contains(&y)
}

fn physical<P: Into<(f64, f64)>>(value: P) -> (f64, f64) {
    value.into()
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(target_os = "macos")]
// `tauri_panel!` requires the explicit `-> ()` in event signatures.
#[allow(clippy::unused_unit)]
mod macos {
    use tauri::{AppHandle, Manager, WebviewWindow};
    use tauri_nspanel::{
        tauri_panel, CollectionBehavior, ManagerExt, PanelLevel, StyleMask, WebviewWindowExt,
    };

    tauri_panel! {
        panel!(PopoverPanel {
            config: {
                can_become_key_window: true,
                is_floating_panel: true
            }
        })

        panel_event!(PopoverEvents {
            window_did_resign_key(notification: &NSNotification) -> ()
        })
    }

    /// Turn the window into a panel that:
    /// - never activates the app, so showing it doesn't switch Spaces;
    /// - may join any Space, including full-screen ones;
    /// - sits above full-screen apps and the menu bar, like a menu.
    pub fn into_panel(window: &WebviewWindow) -> tauri::Result<()> {
        let panel = window.to_panel::<PopoverPanel>()?;
        panel.set_level(PanelLevel::PopUpMenu.value());
        panel.set_collection_behavior(
            CollectionBehavior::new()
                .can_join_all_spaces()
                .full_screen_auxiliary()
                .into(),
        );
        if let Err(e) = panel.add_style_mask(StyleMask::empty().nonactivating_panel().into()) {
            log::warn!("popover: could not make the panel non-activating: {e:?}");
        }

        // The panel replaces Tauri's window delegate, so blur is handled here.
        let events = PopoverEvents::new();
        let app = window.app_handle().clone();
        events.window_did_resign_key(move |_| super::on_blur(&app));
        panel.set_event_handler(Some(events.as_ref()));
        Ok(())
    }

    pub fn show(app: &AppHandle) {
        if let Ok(panel) = app.get_webview_panel(super::POPOVER) {
            panel.show_and_make_key();
        }
    }

    pub fn hide(app: &AppHandle) {
        if let Ok(panel) = app.get_webview_panel(super::POPOVER) {
            panel.hide();
        }
    }
}
