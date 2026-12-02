//! Epson ePOS-Print protocol: turn print documents into renderable segments
//! and build the SOAP reply a real printer would send back.
//!
//! This module is UI- and Tauri-agnostic so it can be tested in isolation.

mod document;
mod raster;
mod response;

pub use document::{parse, Document, Segment};
pub use response::{Answer, ErrorCode};
