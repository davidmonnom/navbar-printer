//! Automatic updates from GitHub Releases (`tauri-plugin-updater`).
//!
//! The app checks at startup, then once a day, and when the user asks. An
//! available update is announced in the main window; installing it restarts
//! the app. Endpoint and public key: `plugins.updater` in `tauri.conf.json`.

use std::{sync::Mutex, time::Duration};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};
use ts_rs::TS;

use crate::{events, state::AppState};

/// Let the app settle before the first check.
const FIRST_CHECK: Duration = Duration::from_secs(10);
const CHECK_EVERY: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Serialize, TS, Clone, Debug, Default, PartialEq)]
#[serde(tag = "state", rename_all = "camelCase")]
#[ts(export)]
pub enum UpdateState {
    /// Nothing to show.
    #[default]
    Idle,
    Checking,
    /// Answer to a check the user asked for.
    UpToDate,
    Available {
        version: String,
        notes: Option<String>,
    },
    Installing,
    /// Only reported for checks the user asked for, and for installs.
    Failed {
        message: String,
    },
}

/// The current state and the update ready to install, if any.
#[derive(Default)]
pub struct Updates {
    state: Mutex<UpdateState>,
    pending: Mutex<Option<Update>>,
}

impl Updates {
    pub fn state(&self) -> UpdateState {
        lock(&self.state).clone()
    }
}

/// Check now and then once a day, while automatic checks are on.
pub fn spawn_periodic_checks(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(FIRST_CHECK).await;
        loop {
            if app.state::<AppState>().config().check_updates {
                check(&app, false).await;
            }
            tokio::time::sleep(CHECK_EVERY).await;
        }
    });
}

/// Look for a newer version. `asked` checks report "up to date" and errors;
/// background checks only report an available update.
pub async fn check(app: &AppHandle, asked: bool) {
    let updates = app.state::<Updates>();
    if matches!(updates.state(), UpdateState::Installing) {
        return;
    }
    if asked {
        set_state(app, UpdateState::Checking);
    }
    let result = match app.updater() {
        Ok(updater) => updater.check().await,
        Err(e) => Err(e),
    };
    let state = match result {
        Ok(Some(update)) => {
            log::info!("update available: {}", update.version);
            let state = UpdateState::Available {
                version: update.version.clone(),
                notes: update.body.clone(),
            };
            *lock(&updates.pending) = Some(update);
            state
        }
        Ok(None) if asked => UpdateState::UpToDate,
        Err(e) if asked => {
            log::warn!("update check failed: {e}");
            UpdateState::Failed {
                message: format!("Could not check for updates ({e})."),
            }
        }
        Err(e) => {
            log::warn!("update check failed: {e}");
            return;
        }
        Ok(None) => return,
    };
    set_state(app, state);
}

/// Download and install the pending update, then restart the app.
pub async fn install(app: &AppHandle) {
    let Some(update) = lock(&app.state::<Updates>().pending).take() else {
        return;
    };
    set_state(app, UpdateState::Installing);
    match update.download_and_install(|_, _| {}, || {}).await {
        Ok(()) => {
            log::info!("update {} installed, restarting", update.version);
            app.restart();
        }
        Err(e) => {
            log::error!("update install failed: {e}");
            set_state(
                app,
                UpdateState::Failed {
                    message: format!("The update could not be installed ({e})."),
                },
            );
        }
    }
}

fn set_state(app: &AppHandle, state: UpdateState) {
    *lock(&app.state::<Updates>().state) = state.clone();
    let _ = app.emit(events::UPDATE, &state);
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}
