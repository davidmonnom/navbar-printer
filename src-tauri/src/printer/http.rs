//! HTTP API impersonating the printer's ePOS-Print endpoint.

use std::{sync::Arc, time::Duration};

use axum::{
    body::Bytes,
    extract::State,
    http::{header, Method, StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::{get, post},
    Router,
};
use tower_http::cors::{Any, CorsLayer};

/// Path of the ePOS-Print service. Prefixed forms such as
/// `/printer/x/cgi-bin/epos/service.cgi` are accepted too.
pub const EPOS_PATH: &str = "/cgi-bin/epos/service.cgi";

/// One ePOS-Print request.
pub struct PrintRequest<'a> {
    pub path: &'a str,
    /// The `timeout` query parameter (milliseconds), if any.
    pub timeout: Option<Duration>,
    pub xml: &'a str,
}

/// The SOAP reply, sent after `delay`.
pub struct PrintReply {
    pub body: String,
    pub delay: Duration,
}

/// Handles one print request.
pub type PrintHandler = Arc<dyn Fn(PrintRequest<'_>) -> PrintReply + Send + Sync>;

pub fn router(on_print: PrintHandler) -> Router {
    // Browsers (e.g. Odoo PoS) call the printer cross-origin, and from a
    // public origin to a private address (Private Network Access).
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST])
        .allow_headers(Any)
        .allow_private_network(true)
        .max_age(Duration::from_secs(600));

    Router::new()
        .route("/", get(index))
        .route("/{*path}", post(print))
        .layer(cors)
        .with_state(on_print)
}

async fn index() -> &'static str {
    "Navbar Printer: Epson ePOS-Print simulator\n"
}

async fn print(State(on_print): State<PrintHandler>, uri: Uri, body: Bytes) -> Response {
    if !uri.path().ends_with(EPOS_PATH) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let xml = String::from_utf8_lossy(&body);
    let reply = on_print(PrintRequest {
        path: uri.path(),
        timeout: request_timeout(uri.query()),
        xml: &xml,
    });
    if !reply.delay.is_zero() {
        tokio::time::sleep(reply.delay).await;
    }
    (
        [(header::CONTENT_TYPE, "text/xml; charset=utf-8")],
        reply.body,
    )
        .into_response()
}

/// The `timeout` query parameter, in milliseconds, as sent by the Epson SDK
/// (`service.cgi?devid=local_printer&timeout=60000`).
fn request_timeout(query: Option<&str>) -> Option<Duration> {
    query?
        .split('&')
        .find_map(|pair| pair.strip_prefix("timeout="))
        .and_then(|ms| ms.parse().ok())
        .map(Duration::from_millis)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;

    fn app() -> Router {
        router(Arc::new(|req| PrintReply {
            body: format!("{}|{}|{:?}", req.path, req.xml, req.timeout),
            delay: Duration::ZERO,
        }))
    }

    async fn body(res: Response) -> String {
        let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    #[tokio::test]
    async fn forwards_print_requests() {
        let res = app()
            .oneshot(
                Request::post("/printer/a/cgi-bin/epos/service.cgi?devid=local_printer")
                    .body(Body::from("<x/>"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(
            body(res).await,
            "/printer/a/cgi-bin/epos/service.cgi|<x/>|None"
        );
    }

    #[test]
    fn reads_the_timeout_parameter() {
        assert_eq!(
            request_timeout(Some("devid=local_printer&timeout=60000")),
            Some(Duration::from_secs(60))
        );
        assert_eq!(request_timeout(Some("devid=local_printer")), None);
        assert_eq!(request_timeout(Some("timeout=abc")), None);
        assert_eq!(request_timeout(None), None);
    }

    #[tokio::test(start_paused = true)]
    async fn waits_before_replying() {
        let app = router(Arc::new(|_| PrintReply {
            body: String::new(),
            delay: Duration::from_secs(5),
        }));
        let start = tokio::time::Instant::now();
        app.oneshot(Request::post(EPOS_PATH).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert!(start.elapsed() >= Duration::from_secs(5));
    }

    #[tokio::test]
    async fn rejects_other_paths() {
        let res = app()
            .oneshot(Request::post("/nope").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn answers_private_network_preflight() {
        let res = app()
            .oneshot(
                Request::options(EPOS_PATH)
                    .header("origin", "https://pos.example.com")
                    .header("access-control-request-method", "POST")
                    .header("access-control-request-private-network", "true")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let headers = res.headers();
        assert_eq!(headers["access-control-allow-origin"], "*");
        assert_eq!(headers["access-control-allow-private-network"], "true");
    }
}
