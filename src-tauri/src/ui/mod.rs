//! Native UI: main window, tray icon, tray popover and app menu.

#[cfg(target_os = "macos")]
pub mod menu;
pub mod popover;
pub mod tray;
pub mod window;
