//! Names of the events sent to the frontend (mirrored in `src/lib/api.ts`).

/// Payload: `Status`.
pub const STATUS: &str = "status";
/// Payload: `Config`.
pub const CONFIG: &str = "config";
/// Payload: `Job`.
pub const JOB: &str = "job";
/// No payload: the job history was cleared.
pub const CLEARED: &str = "cleared";
/// Payload: `UpdateState`.
pub const UPDATE: &str = "update";
