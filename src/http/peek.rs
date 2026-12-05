use super::err_not_found;
use crate::state::State;
use axum::body::Body;
use axum::extract::{Path, State as AxumState};
use axum::response::Response;
use std::sync::Arc;

pub async fn handle(state: AxumState<Arc<State>>, Path(id): Path<String>) -> Response {
    if state.peek(&id) {
        Response::new(Body::empty())
    } else {
        err_not_found("no such connection found\r\n")
    }
}
