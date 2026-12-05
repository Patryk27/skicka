use crate::State;
use axum::body::Body;
use axum::extract::State as AxumState;
use axum::http::{header, HeaderMap, Uri};
use axum::response::Response;
use std::sync::Arc;

pub async fn handle(state: AxumState<Arc<State>>, uri: Uri, headers: HeaderMap) -> Response {
    let wants_html = headers
        .get(header::ACCEPT)
        .and_then(|accept| accept.to_str().ok())
        .is_some_and(|accept| accept.contains("text/html"));

    if wants_html {
        reply_html()
    } else {
        reply_text(&state, &uri, &headers)
    }
}

fn reply_html() -> Response {
    Response::builder()
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .body(Body::from(include_str!("index/index.html")))
        .unwrap()
}

fn reply_text(state: &State, uri: &Uri, headers: &HeaderMap) -> Response {
    let remote = match &state.args().remote {
        Some(remote) => remote.clone(),

        None => {
            let host = headers
                .get(header::HOST)
                .and_then(|host| host.to_str().ok())
                .or_else(|| uri.authority().map(|auth| auth.as_str()))
                .map(ToOwned::to_owned)
                .unwrap_or_else(|| state.args().listen.to_string());

            format!("http://{host}")
        }
    };

    Response::builder()
        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
        .body(Body::from(
            include_str!("index/index.txt")
                .replace("{remote}", &remote)
                .replace('\n', "\r\n"),
        ))
        .unwrap()
}
