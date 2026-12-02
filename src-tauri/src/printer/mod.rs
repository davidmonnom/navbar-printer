//! The simulated printer: HTTP listener lifecycle and job intake.

mod http;
mod network;
pub mod simulation;

use std::{io, sync::Arc, time::Duration};

use serde::Serialize;
use tauri::{async_runtime::JoinHandle, AppHandle, Emitter, Manager};
use ts_rs::TS;

use self::{
    http::{PrintReply, PrintRequest},
    simulation::{Fault, Outcome},
};
use crate::{epos, events, state::AppState, ui};

#[derive(Serialize, TS, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct Status {
    pub online: bool,
    pub port: u16,
    /// User-facing reason the printer could not start.
    pub error: Option<String>,
    /// Local IPv4 addresses, most likely LAN address first.
    pub addresses: Vec<String>,
    /// The fault being simulated, if any.
    pub simulation: Option<Fault>,
}

/// A running HTTP listener.
struct Listener {
    port: u16,
    task: JoinHandle<()>,
}

impl Listener {
    async fn start(app: AppHandle, port: u16) -> io::Result<Self> {
        let socket = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
        let router = http::router(Arc::new(move |req| on_print(&app, req)));
        let task = tauri::async_runtime::spawn(async move {
            if let Err(e) = axum::serve(socket, router).await {
                log::error!("printer server stopped: {e}");
            }
        });
        log::info!("printer listening on port {port}");
        Ok(Self { port, task })
    }

    async fn stop(self) {
        self.task.abort();
        // Wait until the task is dropped so the port is released.
        let _ = self.task.await;
        log::info!("printer stopped (port {})", self.port);
    }
}

#[derive(Default)]
pub struct Printer {
    listener: tokio::sync::Mutex<Option<Listener>>,
}

impl Printer {
    /// Start, stop or restart the listener to match the current settings,
    /// then publish the new status.
    pub async fn sync(app: &AppHandle) -> Status {
        let state = app.state::<AppState>();
        let config = state.config();

        let mut listener = state.printer.listener.lock().await;
        if listener
            .as_ref()
            .is_some_and(|l| !config.online || l.port != config.port)
        {
            listener.take().unwrap().stop().await;
        }

        let mut error = None;
        if config.online && listener.is_none() {
            match Listener::start(app.clone(), config.port).await {
                Ok(l) => *listener = Some(l),
                Err(e) => {
                    log::warn!("cannot listen on port {}: {e}", config.port);
                    error = Some(friendly_bind_error(config.port, &e));
                }
            }
        }

        let status = Status {
            online: listener.is_some(),
            port: config.port,
            error,
            addresses: network::local_addresses(),
            simulation: state.simulation(),
        };
        drop(listener);
        publish(app, status)
    }

    /// Start or stop simulating a printer fault.
    pub fn simulate(app: &AppHandle, fault: Option<Fault>) -> Status {
        let state = app.state::<AppState>();
        state.set_simulation(fault);
        let status = Status {
            simulation: fault,
            ..state.status()
        };
        publish(app, status)
    }
}

/// Store the new status and show it in the tray and the windows.
fn publish(app: &AppHandle, status: Status) -> Status {
    app.state::<AppState>().set_status(status.clone());
    ui::tray::show_status(app, &status);
    let _ = app.emit(events::STATUS, &status);
    status
}

/// Handle one print request and return the SOAP reply.
fn on_print(app: &AppHandle, req: PrintRequest<'_>) -> PrintReply {
    let state = app.state::<AppState>();
    let doc = epos::parse(req.xml, state.config().paper.dots());
    let fault = state.simulation();
    let outcome = answer(&doc, fault, req.timeout);

    // Empty documents are status probes; nothing to show.
    if !(doc.segments.is_empty() && doc.warnings.is_empty()) {
        let job = state
            .jobs()
            .add(req.path, req.xml, doc, outcome.answer, fault);
        let _ = app.emit(events::JOB, &job);
    }
    PrintReply {
        body: outcome.answer.to_xml(),
        delay: outcome.delay,
    }
}

/// A simulated fault wins, as a real printer in that state rejects any job;
/// otherwise the document decides.
fn answer(doc: &epos::Document, fault: Option<Fault>, timeout: Option<Duration>) -> Outcome {
    let parsed = epos::Answer::from_error(doc.error);
    match fault.map(|f| simulation::outcome(f, timeout)) {
        // Still reject an invalid document after a slow print.
        Some(o) if o.answer.error.is_none() => Outcome {
            answer: parsed,
            ..o
        },
        Some(o) => o,
        None => Outcome {
            answer: parsed,
            delay: Duration::ZERO,
        },
    }
}

fn friendly_bind_error(port: u16, e: &io::Error) -> String {
    match e.kind() {
        io::ErrorKind::AddrInUse => format!(
            "Port {port} is already used by another application. Pick another port in Settings."
        ),
        io::ErrorKind::PermissionDenied => {
            format!("Port {port} needs administrator rights. Pick a port above 1024 in Settings.")
        }
        _ => format!("The printer could not start on port {port} ({e})."),
    }
}
