//! User settings, persisted with `tauri-plugin-store`.

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Runtime};
use tauri_plugin_store::StoreExt;
use ts_rs::TS;

use crate::error::Result;

const STORE_FILE: &str = "settings.json";
const CONFIG_KEY: &str = "config";
/// The port Epson printers use for ePOS-Print over HTTP.
pub const DEFAULT_PORT: u16 = 8008;

#[derive(Serialize, Deserialize, TS, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[ts(export)]
pub enum Paper {
    #[default]
    #[serde(rename = "80mm")]
    Mm80,
    #[serde(rename = "58mm")]
    Mm58,
}

impl Paper {
    /// Printable width in dots (203 dpi Epson TM printers).
    pub const fn dots(self) -> u32 {
        match self {
            Paper::Mm80 => 576,
            Paper::Mm58 => 384,
        }
    }
}

#[derive(Serialize, Deserialize, TS, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Config {
    pub port: u16,
    pub paper: Paper,
    /// Whether the printer should accept jobs.
    pub online: bool,
    /// Whether to look for a new version at startup and once a day.
    pub check_updates: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            port: DEFAULT_PORT,
            paper: Paper::default(),
            online: true,
            check_updates: true,
        }
    }
}

/// Load the saved settings, falling back to defaults.
pub fn load<R: Runtime>(app: &AppHandle<R>) -> Config {
    let saved = app
        .store(STORE_FILE)
        .ok()
        .and_then(|store| store.get(CONFIG_KEY))
        .and_then(|value| serde_json::from_value(value).ok());
    saved.unwrap_or_default()
}

pub fn save<R: Runtime>(app: &AppHandle<R>, config: &Config) -> Result<()> {
    let store = app.store(STORE_FILE)?;
    store.set(CONFIG_KEY, serde_json::to_value(config)?);
    store.save()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_fields_use_defaults() {
        let config: Config = serde_json::from_str(r#"{"paper":"58mm"}"#).unwrap();
        assert_eq!(config.paper, Paper::Mm58);
        assert_eq!(config.port, DEFAULT_PORT);
        assert!(config.online);
    }
}
