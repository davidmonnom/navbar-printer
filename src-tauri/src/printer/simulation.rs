//! Simulated printer faults, so users can check how the Point of Sale
//! reacts without unplugging a real printer.
//!
//! Each fault answers like a real Epson printer: the ePOS-Print error code
//! and ASB status bits it would report (see [`crate::epos::Answer`]).

use std::time::Duration;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::epos::{Answer, ErrorCode};

/// How long a slow print takes.
pub const SLOW_PRINT: Duration = Duration::from_secs(5);
/// How long an offline printer waits when the request has no `timeout`.
const OFFLINE_WAIT: Duration = Duration::from_secs(5);
/// Longest we keep a request waiting, whatever its `timeout`.
const MAX_WAIT: Duration = Duration::from_secs(30);

#[derive(Serialize, Deserialize, TS, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Fault {
    /// `EPTR_REC_EMPTY`: no paper.
    PaperEnd,
    /// `EPTR_COVER_OPEN`: the cover is open.
    CoverOpen,
    /// `EPTR_CUTTER`: the auto-cutter is jammed.
    CutterError,
    /// `EX_TIMEOUT`: the printer stays offline until the request times out.
    Offline,
    /// `DeviceNotFound`: no printer with the requested device ID.
    WrongDeviceId,
    /// Prints successfully, but takes [`SLOW_PRINT`].
    Slow,
}

impl Fault {
    pub const ALL: [Fault; 6] = [
        Fault::PaperEnd,
        Fault::CoverOpen,
        Fault::CutterError,
        Fault::Offline,
        Fault::WrongDeviceId,
        Fault::Slow,
    ];

    /// Stable identifier, the same as in the frontend.
    pub fn id(self) -> &'static str {
        match self {
            Fault::PaperEnd => "paperEnd",
            Fault::CoverOpen => "coverOpen",
            Fault::CutterError => "cutterError",
            Fault::Offline => "offline",
            Fault::WrongDeviceId => "wrongDeviceId",
            Fault::Slow => "slow",
        }
    }

    /// Menu label (mirrored in `src/lib/format.ts`).
    pub fn label(self) -> &'static str {
        match self {
            Fault::PaperEnd => "Out of paper",
            Fault::CoverOpen => "Cover open",
            Fault::CutterError => "Paper cutter jammed",
            Fault::Offline => "Printer offline",
            Fault::WrongDeviceId => "Wrong device ID",
            Fault::Slow => "Slow printing",
        }
    }
}

/// The answer to a request and how long to wait before sending it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outcome {
    pub answer: Answer,
    pub delay: Duration,
}

/// How the printer answers while `fault` is simulated. `timeout` is the
/// request's `timeout` query parameter, if any.
pub fn outcome(fault: Fault, timeout: Option<Duration>) -> Outcome {
    let now = |code| Outcome {
        answer: Answer::failure(code),
        delay: Duration::ZERO,
    };
    let timed_out = |after: Duration| Outcome {
        answer: Answer::failure(ErrorCode::Timeout),
        delay: after.min(MAX_WAIT),
    };
    match fault {
        Fault::PaperEnd => now(ErrorCode::RecEmpty),
        Fault::CoverOpen => now(ErrorCode::CoverOpen),
        Fault::CutterError => now(ErrorCode::Cutter),
        Fault::WrongDeviceId => now(ErrorCode::DeviceNotFound),
        Fault::Offline => timed_out(timeout.unwrap_or(OFFLINE_WAIT)),
        Fault::Slow => match timeout {
            Some(timeout) if timeout < SLOW_PRINT => timed_out(timeout),
            _ => Outcome {
                answer: Answer::success(),
                delay: SLOW_PRINT,
            },
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn immediate_faults_return_epson_codes() {
        let code = |fault| outcome(fault, None).answer.code();
        assert_eq!(code(Fault::PaperEnd), "EPTR_REC_EMPTY");
        assert_eq!(code(Fault::CoverOpen), "EPTR_COVER_OPEN");
        assert_eq!(code(Fault::CutterError), "EPTR_CUTTER");
        assert_eq!(code(Fault::WrongDeviceId), "DeviceNotFound");
        assert_eq!(outcome(Fault::PaperEnd, None).delay, Duration::ZERO);
    }

    #[test]
    fn offline_waits_for_the_request_timeout() {
        let o = outcome(Fault::Offline, Some(Duration::from_millis(1500)));
        assert_eq!(o.answer.code(), "EX_TIMEOUT");
        assert_eq!(o.delay, Duration::from_millis(1500));
        assert_eq!(outcome(Fault::Offline, None).delay, OFFLINE_WAIT);
        assert_eq!(
            outcome(Fault::Offline, Some(Duration::from_secs(600))).delay,
            MAX_WAIT
        );
    }

    #[test]
    fn slow_print_succeeds_unless_it_times_out() {
        let o = outcome(Fault::Slow, None);
        assert_eq!((o.answer.error, o.delay), (None, SLOW_PRINT));
        let o = outcome(Fault::Slow, Some(Duration::from_secs(2)));
        assert_eq!(o.answer.code(), "EX_TIMEOUT");
        assert_eq!(o.delay, Duration::from_secs(2));
    }

    #[test]
    fn ids_match_serde_names() {
        for fault in Fault::ALL {
            assert_eq!(
                serde_json::to_string(&fault).unwrap(),
                format!("\"{}\"", fault.id())
            );
        }
    }
}
