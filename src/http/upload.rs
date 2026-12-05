use super::{err_not_found, ERR_INTENT_TIMEOUT};
use crate::State;
use axum::body::Body;
use axum::extract::{Path, State as AxumState};
use axum::http::StatusCode;
use axum::response::Response;
use std::sync::Arc;

pub async fn handle(state: AxumState<Arc<State>>, Path(id): Path<String>, body: Body) -> Response {
    let Some(on_completed) = state.upload(&id, body.into_data_stream()) else {
        return err_not_found("no such connection found (link expired or already used)\r\n");
    };

    let reason = match on_completed.await {
        Ok(Ok(())) => {
            return Response::new(Body::empty());
        }

        Ok(Err(reason)) => reason,
        Err(_) => ERR_INTENT_TIMEOUT,
    };

    Response::builder()
        .status(StatusCode::INTERNAL_SERVER_ERROR)
        .body(Body::from(format!("{reason}\r\n")))
        .unwrap()
}
