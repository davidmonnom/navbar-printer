use serde::{Serialize, Serializer};

/// Errors returned to the frontend. Messages are user-facing.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("The port must be a number between 1 and 65535.")]
    InvalidPort,
    #[error("This ticket has no image to save.")]
    NoImage,
    #[error("Could not save the settings: {0}")]
    Store(#[from] tauri_plugin_store::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Tauri(#[from] tauri::Error),
}

impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

pub type Result<T, E = Error> = std::result::Result<T, E>;
