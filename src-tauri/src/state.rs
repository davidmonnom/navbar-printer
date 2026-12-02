use std::sync::{Mutex, MutexGuard};

use crate::{
    config::Config,
    jobs::JobStore,
    printer::{simulation::Fault, Printer, Status},
};

/// Application state shared by commands, the HTTP server and the UI.
#[derive(Default)]
pub struct AppState {
    config: Mutex<Config>,
    status: Mutex<Status>,
    jobs: Mutex<JobStore>,
    /// Not saved: every launch starts with a working printer.
    simulation: Mutex<Option<Fault>>,
    pub printer: Printer,
}

impl AppState {
    pub fn new(config: Config) -> Self {
        Self {
            config: Mutex::new(config),
            ..Default::default()
        }
    }

    pub fn config(&self) -> Config {
        lock(&self.config).clone()
    }

    /// Apply `change` to the settings and return the result.
    pub fn update_config(&self, change: impl FnOnce(&mut Config)) -> Config {
        let mut config = lock(&self.config);
        change(&mut config);
        config.clone()
    }

    pub fn status(&self) -> Status {
        lock(&self.status).clone()
    }

    pub fn set_status(&self, status: Status) {
        *lock(&self.status) = status;
    }

    pub fn simulation(&self) -> Option<Fault> {
        *lock(&self.simulation)
    }

    pub fn set_simulation(&self, fault: Option<Fault>) {
        *lock(&self.simulation) = fault;
    }

    pub fn jobs(&self) -> MutexGuard<'_, JobStore> {
        lock(&self.jobs)
    }
}

/// Lock a mutex, recovering the data if another thread panicked while
/// holding it (the state stays usable).
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}
