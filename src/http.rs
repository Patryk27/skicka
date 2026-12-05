pub mod index;
pub mod peek;
pub mod recv;
pub mod reserve;
pub mod send;
pub mod upload;

use axum::body::Body;
use axum::http::StatusCode;
use axum::response::Response;

const ERR_INTENT_TIMEOUT: &str = "nobody started downloading in time";

fn err_not_found(body: &'static str) -> Response {
    Response::builder()
        .status(StatusCode::NOT_FOUND)
        .body(Body::from(body))
        .unwrap()
}
