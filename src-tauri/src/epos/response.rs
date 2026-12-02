//! The SOAP reply a printer sends back: `success`, an error `code` and an
//! ASB `status` bit field.
//!
//! Codes and status bits are those of the Epson ePOS SDK (`epos-2.x.js`,
//! `ASB_*` constants).

/// ASB status bits (`ePOSBuilder.ASB_*` in the Epson ePOS SDK).
pub mod asb {
    pub const OFF_LINE: u32 = 0x0000_0008;
    pub const COVER_OPEN: u32 = 0x0000_0020;
    pub const AUTOCUTTER_ERR: u32 = 0x0000_0800;
    pub const RECEIPT_END: u32 = 0x0008_0000;
}

/// Status reported with a successful print. Kept from the original
/// simulator: `ASB_PRINT_SUCCESS` plus the idle bits of a real printer.
const SUCCESS_STATUS: u32 = 251_658_262;

/// ePOS-Print error codes we may answer with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    /// The request is not a well-formed ePOS-Print document.
    SchemaError,
    /// No printer with the requested `devid`.
    DeviceNotFound,
    /// Out of paper.
    RecEmpty,
    /// The printer cover is open.
    CoverOpen,
    /// The auto-cutter is jammed.
    Cutter,
    /// The printer stayed offline past the request timeout.
    Timeout,
}

impl ErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorCode::SchemaError => "SchemaError",
            ErrorCode::DeviceNotFound => "DeviceNotFound",
            ErrorCode::RecEmpty => "EPTR_REC_EMPTY",
            ErrorCode::CoverOpen => "EPTR_COVER_OPEN",
            ErrorCode::Cutter => "EPTR_CUTTER",
            ErrorCode::Timeout => "EX_TIMEOUT",
        }
    }

    /// The status bits a printer reports along with this error.
    fn status(self) -> u32 {
        use asb::*;
        match self {
            ErrorCode::SchemaError => 0,
            // The printer itself never answered.
            ErrorCode::DeviceNotFound => 0,
            ErrorCode::RecEmpty => OFF_LINE | RECEIPT_END,
            ErrorCode::CoverOpen => OFF_LINE | COVER_OPEN,
            ErrorCode::Cutter => OFF_LINE | AUTOCUTTER_ERR,
            ErrorCode::Timeout => OFF_LINE,
        }
    }
}

/// What the printer answers to one request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Answer {
    pub error: Option<ErrorCode>,
    pub status: u32,
}

impl Answer {
    pub fn success() -> Self {
        Self {
            error: None,
            status: SUCCESS_STATUS,
        }
    }

    pub fn failure(code: ErrorCode) -> Self {
        Self {
            error: Some(code),
            status: code.status(),
        }
    }

    pub fn from_error(error: Option<ErrorCode>) -> Self {
        error.map_or_else(Self::success, Self::failure)
    }

    /// The `code` attribute: empty on success.
    pub fn code(self) -> &'static str {
        self.error.map_or("", ErrorCode::as_str)
    }

    /// The SOAP envelope sent back to the client.
    pub fn to_xml(self) -> String {
        format!(
            concat!(
                r#"<?xml version="1.0" encoding="utf-8"?>"#,
                r#"<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/"><s:Body>"#,
                r#"<response success="{}" code="{}" status="{}" battery="0" "#,
                r#"xmlns="http://www.epson-pos.com/schemas/2011/03/epos-print"></response>"#,
                r#"</s:Body></s:Envelope>"#
            ),
            self.error.is_none(),
            self.code(),
            self.status
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn success_reply() {
        let xml = Answer::success().to_xml();
        assert!(xml.contains(r#"success="true" code="" status="251658262""#));
    }

    #[test]
    fn schema_error_reply() {
        let xml = Answer::failure(ErrorCode::SchemaError).to_xml();
        assert!(xml.contains(r#"success="false" code="SchemaError" status="0""#));
    }

    #[test]
    fn paper_end_reports_offline_and_receipt_end() {
        let answer = Answer::failure(ErrorCode::RecEmpty);
        assert_eq!(answer.status, 8 | 524_288);
        assert!(answer
            .to_xml()
            .contains(r#"success="false" code="EPTR_REC_EMPTY" status="524296""#));
    }

    #[test]
    fn success_status_has_print_success_bit() {
        const ASB_PRINT_SUCCESS: u32 = 0x0000_0002;
        assert_ne!(Answer::success().status & ASB_PRINT_SUCCESS, 0);
    }
}
