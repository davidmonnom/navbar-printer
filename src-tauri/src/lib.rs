//! Navbar Printer: a tray app that impersonates an Epson ePOS-Print printer
//! and shows the tickets it receives.
//!
//! - [`epos`]: protocol parsing (pure, no Tauri).
//! - [`printer`]: HTTP listener and job intake.
//! - [`commands`]: API used by the web frontend.
//! - [`ui`]: native windows, tray and menus.

mod commands;
mod config;
mod epos;
mod error;
mod events;
mod jobs;
mod printer;
mod state;
mod ui;
mod updater;

use tauri::{Manager, RunEvent, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;

use crate::{printer::Printer, state::AppState, ui::popover::POPOVER, ui::window::MAIN};

/// Passed by the login item, so the app starts quietly in the tray.
const AUTOSTART_ARG: &str = "--autostart";

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        // Must be first: a second launch focuses the running app instead.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            ui::window::show(app);
        }));
    // Native panels for the tray popover (works above full-screen apps).
    #[cfg(target_os = "macos")]
    let builder = builder.plugin(tauri_nspanel::init());

    let app = builder
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .build(),
        )
        .plugin(tauri_plugin_store::Builder::new().build())
        // "Open at login", toggled from the settings dialog.
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec![AUTOSTART_ARG]),
        ))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            commands::get_snapshot,
            commands::update_config,
            commands::set_online,
            commands::set_simulation,
            commands::set_check_updates,
            commands::get_update_state,
            commands::check_for_updates,
            commands::install_update,
            commands::clear_jobs,
            commands::save_receipt_image,
            commands::open_main_window,
            commands::quit_app,
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            app.manage(AppState::new(config::load(&handle)));
            app.manage(updater::Updates::default());
            #[cfg(target_os = "macos")]
            app.set_menu(ui::menu::create(&handle)?)?;
            ui::popover::create(&handle)?;
            ui::tray::create(&handle)?;
            // The main window starts hidden (tauri.conf.json): show it,
            // unless the app was started at login.
            if std::env::args().any(|arg| arg == AUTOSTART_ARG) {
                ui::window::hide(&handle);
            } else {
                ui::window::show(&handle);
            }
            updater::spawn_periodic_checks(handle.clone());
            tauri::async_runtime::spawn(async move {
                Printer::sync(&handle).await;
            });
            Ok(())
        })
        .on_menu_event(|_app, _event| {
            #[cfg(target_os = "macos")]
            ui::menu::on_event(_app, &_event);
        })
        .on_window_event(|window, event| match event {
            // Red button, ⌘W, Alt+F4: hide, keep running in the tray.
            WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                match window.label() {
                    MAIN => ui::window::hide(window.app_handle()),
                    _ => {
                        let _ = window.hide();
                    }
                }
            }
            // macOS handles this on the panel itself (see ui::popover).
            WindowEvent::Focused(false) if window.label() == POPOVER => {
                ui::popover::on_blur(window.app_handle());
            }
            _ => {}
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|app, event| match event {
        // Exit requested by the OS or window manager (our own Quit passes an
        // exit code): close the GUI but keep the printer running.
        RunEvent::ExitRequested {
            code: None, api, ..
        } => {
            api.prevent_exit();
            ui::window::hide(app);
        }
        // macOS: clicking the Dock icon brings the window back.
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => ui::window::show(app),
        _ => {}
    });
}
