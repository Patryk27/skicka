use super::ERR_INTENT_TIMEOUT;
use crate::state::{CreateError, State, Upload};
use axum::body::Body;
use axum::extract::{self, State as AxumState};
use axum::response::Response;
use futures::{stream, StreamExt};
use serde::Deserialize;
use std::convert::Infallible;
use std::sync::Arc;

#[derive(Debug, Deserialize)]
pub struct Query {
    pub name: Option<String>,
}

pub async fn handle(
    state: AxumState<Arc<State>>,
    query: extract::Query<Query>,
    body: Body,
) -> Result<Response, CreateError> {
    let (upload, on_completed) = Upload::new(body.into_data_stream());
    let id = state.create(query.0.name, Some(upload))?;
    let link = format!("{}\r\n", state.link(&id));

    let outcome = async move {
        match on_completed.await {
            Ok(Ok(())) => String::default(),
            Ok(Err(reason)) => format!("error: {reason}\r\n"),
            Err(_) => format!("error: {ERR_INTENT_TIMEOUT}\r\n"),
        }
    };

    let lines = stream::iter([link]).chain(stream::once(outcome));

    Ok(Response::new(Body::from_stream(
        lines.map(Ok::<_, Infallible>),
    )))
}
