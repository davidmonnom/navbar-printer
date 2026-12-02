//! Parsing of ePOS-Print XML documents into renderable [`Segment`]s.
//!
//! A print request is a SOAP envelope wrapping an `<epos-print>` element whose
//! children are print commands (`<text>`, `<image>`, `<feed>`, `<cut>`, ...).

use base64::{engine::general_purpose::STANDARD, Engine};
use quick_xml::{
    escape::resolve_predefined_entity,
    events::{BytesStart, Event},
    Reader, XmlVersion,
};
use serde::Serialize;
use ts_rs::TS;

use super::{
    raster::{self, RasterSpec},
    ErrorCode,
};

/// One printable piece of a ticket.
#[derive(Serialize, TS, Clone, Debug, PartialEq)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export)]
pub enum Segment {
    #[serde(rename_all = "camelCase")]
    Text {
        text: String,
        bold: bool,
        underline: bool,
        reverse: bool,
        /// Horizontal magnification (1-8).
        width: u8,
        /// Vertical magnification (1-8).
        height: u8,
        align: String,
    },
    #[serde(rename_all = "camelCase")]
    Image {
        width: u32,
        height: u32,
        /// `data:image/png;base64,...`
        png: String,
    },
    /// Barcode or 2D symbol (QR code...), shown with its data.
    #[serde(rename_all = "camelCase")]
    Code {
        kind: String,
        data: String,
    },
    Cut,
    /// Cash drawer kick.
    Pulse,
    #[serde(rename_all = "camelCase")]
    Unsupported {
        element: String,
    },
}

/// Result of parsing one print request.
#[derive(Debug, Default)]
pub struct Document {
    pub segments: Vec<Segment>,
    /// User-facing notes about things a real printer would do differently.
    pub warnings: Vec<String>,
    /// PNG bytes of the last raster image, if any.
    pub last_png: Option<Vec<u8>>,
    /// Set when the request must be rejected.
    pub error: Option<ErrorCode>,
}

/// Parse an ePOS-Print request for a paper `paper_dots` wide.
pub fn parse(xml: &str, paper_dots: u32) -> Document {
    Parser::new(paper_dots).run(xml)
}

/// Text attributes. In ePOS they are sticky: once set, they apply to every
/// following `<text>` until changed again.
#[derive(Clone)]
struct TextStyle {
    bold: bool,
    underline: bool,
    reverse: bool,
    width: u8,
    height: u8,
    align: String,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            bold: false,
            underline: false,
            reverse: false,
            width: 1,
            height: 1,
            align: "left".into(),
        }
    }
}

impl TextStyle {
    fn apply(&mut self, attrs: &Attrs) {
        for (key, value) in &attrs.0 {
            let on = value == "true";
            let size = || value.parse().unwrap_or(1).clamp(1, 8);
            match key.as_str() {
                "em" => self.bold = on,
                "ul" => self.underline = on,
                "reverse" => self.reverse = on,
                "dw" => self.width = if on { 2 } else { 1 },
                "dh" => self.height = if on { 2 } else { 1 },
                "width" => self.width = size(),
                "height" => self.height = size(),
                "align" => self.align.clone_from(value),
                _ => {}
            }
        }
    }

    fn segment(&self, text: String) -> Segment {
        Segment::Text {
            text,
            bold: self.bold,
            underline: self.underline,
            reverse: self.reverse,
            width: self.width,
            height: self.height,
            align: self.align.clone(),
        }
    }
}

/// Element attributes, keyed by local name.
#[derive(Default)]
struct Attrs(Vec<(String, String)>);

impl Attrs {
    fn from_element(e: &BytesStart) -> Self {
        Self(
            e.attributes()
                .flatten()
                .map(|a| {
                    let key = a.key.local_name().as_ref().to_string();
                    let value = a
                        .normalized_value(XmlVersion::Implicit1_0)
                        .map(|v| v.into_owned())
                        .unwrap_or_default();
                    (key, value)
                })
                .collect(),
        )
    }

    fn get(&self, key: &str) -> Option<&str> {
        self.0
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }
}

/// An element whose text content we are collecting.
struct Pending {
    name: String,
    attrs: Attrs,
    text: String,
}

/// Elements whose text content carries data.
const CONTENT_ELEMENTS: &[&str] = &["text", "image", "barcode", "symbol"];
/// Wrapper elements we walk through.
const CONTAINER_ELEMENTS: &[&str] = &["Envelope", "Header", "Body", "epos-print", "parameter"];

struct Parser {
    paper_dots: u32,
    style: TextStyle,
    doc: Document,
}

impl Parser {
    fn new(paper_dots: u32) -> Self {
        Self {
            paper_dots,
            style: TextStyle::default(),
            doc: Document::default(),
        }
    }

    fn run(mut self, xml: &str) -> Document {
        let mut reader = Reader::from_str(xml);
        let mut pending: Option<Pending> = None;

        loop {
            match reader.read_event() {
                Ok(Event::Start(e)) => {
                    let name = local_name(&e);
                    let attrs = Attrs::from_element(&e);
                    if CONTENT_ELEMENTS.contains(&name.as_str()) {
                        pending = Some(Pending {
                            name,
                            attrs,
                            text: String::new(),
                        });
                    } else {
                        self.command(&name, &attrs);
                    }
                }
                Ok(Event::Empty(e)) => {
                    let name = local_name(&e);
                    let attrs = Attrs::from_element(&e);
                    if CONTENT_ELEMENTS.contains(&name.as_str()) {
                        self.content(&name, &attrs, "");
                    } else {
                        self.command(&name, &attrs);
                    }
                }
                Ok(Event::Text(t)) => {
                    if let Some(p) = pending.as_mut() {
                        p.text.push_str(&t.xml10_content());
                    }
                }
                Ok(Event::CData(t)) => {
                    if let Some(p) = pending.as_mut() {
                        p.text.push_str(&t.xml10_content());
                    }
                }
                Ok(Event::GeneralRef(r)) => {
                    if let Some(p) = pending.as_mut() {
                        match r.resolve_char_ref() {
                            Ok(Some(ch)) => p.text.push(ch),
                            _ => p.text.push_str(resolve_predefined_entity(&r).unwrap_or("")),
                        }
                    }
                }
                Ok(Event::End(e)) => {
                    let name = e.local_name().as_ref().to_string();
                    if pending.as_ref().is_some_and(|p| p.name == name) {
                        let p = pending.take().unwrap();
                        self.content(&p.name, &p.attrs, &p.text);
                    }
                }
                Ok(Event::Eof) => break,
                Ok(_) => {}
                Err(_) => {
                    self.doc
                        .warnings
                        .push("This ticket is not a valid ePOS-Print document.".into());
                    self.doc.error = Some(ErrorCode::SchemaError);
                    break;
                }
            }
        }
        self.doc
    }

    /// A command element without content.
    fn command(&mut self, name: &str, attrs: &Attrs) {
        let segments = &mut self.doc.segments;
        match name {
            n if CONTAINER_ELEMENTS.contains(&n) => {}
            "feed" => {
                let lines = attrs
                    .get("line")
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(1)
                    .min(255);
                segments.push(self.style.segment("\n".repeat(lines)));
            }
            "cut" => segments.push(Segment::Cut),
            "pulse" => segments.push(Segment::Pulse),
            other => segments.push(Segment::Unsupported {
                element: other.to_string(),
            }),
        }
    }

    /// A content element, once its text has been fully read.
    fn content(&mut self, name: &str, attrs: &Attrs, text: &str) {
        match name {
            "text" => {
                self.style.apply(attrs);
                if !text.is_empty() {
                    self.doc.segments.push(self.style.segment(text.to_string()));
                }
            }
            "image" => self.image(attrs, text),
            "barcode" | "symbol" => self.doc.segments.push(Segment::Code {
                kind: attrs.get("type").unwrap_or(name).to_string(),
                data: text.to_string(),
            }),
            _ => {}
        }
    }

    fn image(&mut self, attrs: &Attrs, data: &str) {
        let spec = RasterSpec {
            width: attrs.get("width"),
            height: attrs.get("height"),
            mode: attrs.get("mode"),
            compress: attrs.get("compress"),
        };
        match raster::decode(&spec, data, self.paper_dots) {
            Ok(raster) => {
                self.doc.warnings.extend(raster.warnings);
                self.doc.segments.push(Segment::Image {
                    width: raster.width,
                    height: raster.height,
                    png: format!("data:image/png;base64,{}", STANDARD.encode(&raster.png)),
                });
                self.doc.last_png = Some(raster.png);
            }
            Err(message) => self.doc.warnings.push(message),
        }
    }
}

fn local_name(e: &BytesStart) -> String {
    e.local_name().as_ref().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wrap(body: &str) -> String {
        format!(
            r#"<?xml version="1.0" encoding="utf-8"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/"><s:Body><epos-print xmlns="http://www.epson-pos.com/schemas/2011/03/epos-print">{body}</epos-print></s:Body></s:Envelope>"#
        )
    }

    fn text_of(segment: &Segment) -> &str {
        match segment {
            Segment::Text { text, .. } => text,
            other => panic!("expected text, got {other:?}"),
        }
    }

    #[test]
    fn parses_image_and_commands() {
        let doc = parse(
            &wrap(
                r#"<image width="8" height="2" mode="mono">/wA=</image><cut type="feed"/><pulse/>"#,
            ),
            576,
        );
        assert!(doc.error.is_none());
        assert!(doc.warnings.is_empty(), "{:?}", doc.warnings);
        assert!(matches!(
            doc.segments[0],
            Segment::Image {
                width: 8,
                height: 2,
                ..
            }
        ));
        assert_eq!(doc.segments[1], Segment::Cut);
        assert_eq!(doc.segments[2], Segment::Pulse);
        assert!(doc.last_png.is_some());
    }

    #[test]
    fn resolves_entities_in_text() {
        let doc = parse(&wrap("<text>A&#10;B &amp; C&#x41;</text>"), 576);
        assert_eq!(text_of(&doc.segments[0]), "A\nB & CA");
    }

    #[test]
    fn text_styles_are_sticky() {
        let doc = parse(
            &wrap(r#"<text em="true" align="center">Hello&#10;</text><text>World</text>"#),
            576,
        );
        match &doc.segments[1] {
            Segment::Text {
                text, bold, align, ..
            } => {
                assert_eq!(text, "World");
                assert!(*bold);
                assert_eq!(align, "center");
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn style_only_text_element_updates_style() {
        let doc = parse(&wrap(r#"<text dw="true" dh="true"/><text>Big</text>"#), 576);
        assert!(matches!(
            doc.segments[0],
            Segment::Text {
                width: 2,
                height: 2,
                ..
            }
        ));
    }

    #[test]
    fn feed_inserts_blank_lines() {
        let doc = parse(&wrap(r#"<feed line="3"/>"#), 576);
        assert_eq!(text_of(&doc.segments[0]), "\n\n\n");
    }

    #[test]
    fn codes_keep_their_data() {
        let doc = parse(
            &wrap(r#"<symbol type="qrcode_model_2">https://x.y</symbol>"#),
            576,
        );
        assert_eq!(
            doc.segments[0],
            Segment::Code {
                kind: "qrcode_model_2".into(),
                data: "https://x.y".into()
            }
        );
    }

    #[test]
    fn malformed_xml_is_rejected() {
        let doc = parse("<epos-print><text>oops</epos-print>", 576);
        assert_eq!(doc.error, Some(ErrorCode::SchemaError));
    }

    #[test]
    fn image_errors_become_warnings() {
        let doc = parse(
            &wrap(r#"<image width="8" height="1" mode="gray16">AA==</image>"#),
            576,
        );
        assert!(doc.segments.is_empty());
        assert_eq!(doc.warnings.len(), 1);
    }
}
