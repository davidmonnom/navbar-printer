/// ePOS-Print error codes we may answer with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    /// The request is not a well-formed ePOS-Print document.
    SchemaError,
}

impl ErrorCode {
    fn as_str(self) -> &'static str {
        match self {
            ErrorCode::SchemaError => "SchemaError",
        }
    }
}

/// The SOAP envelope an Epson printer returns for a print request.
pub fn reply(error: Option<ErrorCode>) -> String {
    let (success, code) = match error {
        None => ("true", ""),
        Some(code) => ("false", code.as_str()),
    };
    format!(
        concat!(
            r#"<?xml version="1.0" encoding="utf-8"?>"#,
            r#"<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/"><s:Body>"#,
            r#"<response success="{}" code="{}" status="251658262" battery="0" "#,
            r#"xmlns="http://www.epson-pos.com/schemas/2011/03/epos-print"></response>"#,
            r#"</s:Body></s:Envelope>"#
        ),
        success, code
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn success_reply() {
        let xml = reply(None);
        assert!(xml.contains(r#"success="true" code="""#));
    }

    #[test]
    fn error_reply() {
        let xml = reply(Some(ErrorCode::SchemaError));
        assert!(xml.contains(r#"success="false" code="SchemaError""#));
    }
}
