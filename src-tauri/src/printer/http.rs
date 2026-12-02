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

/// Handles one print request: `(path, xml) -> SOAP reply`.
pub type PrintHandler = Arc<dyn Fn(&str, &str) -> String + Send + Sync>;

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
    let reply = on_print(uri.path(), &xml);
    ([(header::CONTENT_TYPE, "text/xml; charset=utf-8")], reply).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;

    fn app() -> Router {
        router(Arc::new(|path, xml| format!("{path}|{xml}")))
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
        assert_eq!(body(res).await, "/printer/a/cgi-bin/epos/service.cgi|<x/>");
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
