//! Commands invoked by the frontend (see `src/lib/api.ts`).

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_opener::OpenerExt;
use ts_rs::TS;

use crate::{
    config::{self, Config, Paper},
    error::{Error, Result},
    events,
    jobs::Job,
    printer::{simulation::Fault, Printer, Status},
    state::AppState,
    ui, updater,
    updater::{UpdateState, Updates},
};

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Snapshot {
    config: Config,
    status: Status,
    jobs: Vec<Job>,
}

#[tauri::command]
pub fn get_snapshot(state: State<'_, AppState>) -> Snapshot {
    Snapshot {
        config: state.config(),
        status: state.status(),
        jobs: state.jobs().list(),
    }
}

#[tauri::command]
pub async fn update_config(app: AppHandle, port: u16, paper: Paper) -> Result<Status> {
    if port == 0 {
        return Err(Error::InvalidPort);
    }
    let config = app.state::<AppState>().update_config(|c| {
        c.port = port;
        c.paper = paper;
    });
    config::save(&app, &config)?;
    let _ = app.emit(events::CONFIG, &config);
    Ok(Printer::sync(&app).await)
}

#[tauri::command]
pub async fn set_online(app: AppHandle, online: bool) -> Result<Status> {
    let config = app.state::<AppState>().update_config(|c| c.online = online);
    config::save(&app, &config)?;
    Ok(Printer::sync(&app).await)
}

/// Simulate a printer fault, or stop with `None`.
#[tauri::command]
pub fn set_simulation(app: AppHandle, fault: Option<Fault>) -> Status {
    Printer::simulate(&app, fault)
}

#[tauri::command]
pub fn set_check_updates(app: AppHandle, enabled: bool) -> Result<()> {
    let config = app
        .state::<AppState>()
        .update_config(|c| c.check_updates = enabled);
    config::save(&app, &config)?;
    let _ = app.emit(events::CONFIG, &config);
    Ok(())
}

#[tauri::command]
pub fn get_update_state(updates: State<'_, Updates>) -> UpdateState {
    updates.state()
}

#[tauri::command]
pub async fn check_for_updates(app: AppHandle) {
    updater::check(&app, true).await;
}

#[tauri::command]
pub async fn install_update(app: AppHandle) {
    updater::install(&app).await;
}

#[tauri::command]
pub fn clear_jobs(app: AppHandle) {
    app.state::<AppState>().jobs().clear();
    let _ = app.emit(events::CLEARED, ());
}

/// Save the ticket image to the Downloads folder, reveal it, return its path.
#[tauri::command]
pub fn save_receipt_image(app: AppHandle, id: u64) -> Result<String> {
    let png = app
        .state::<AppState>()
        .jobs()
        .image(id)
        .map(<[u8]>::to_vec)
        .ok_or(Error::NoImage)?;

    let dir = app
        .path()
        .download_dir()
        .or_else(|_| app.path().home_dir())?;
    let mut path = dir.join(format!("ticket-{id}.png"));
    let mut n = 1;
    while path.exists() {
        n += 1;
        path = dir.join(format!("ticket-{id}-{n}.png"));
    }
    std::fs::write(&path, png)?;
    let _ = app.opener().reveal_item_in_dir(&path);
    Ok(path.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn open_main_window(app: AppHandle) {
    ui::window::show(&app);
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    app.exit(0);
}
