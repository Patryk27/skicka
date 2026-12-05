use super::send::Query;
use crate::state::{CreateError, State};
use axum::body::Body;
use axum::extract::{self, State as AxumState};
use axum::response::Response;
use std::sync::Arc;

pub async fn handle(
    state: AxumState<Arc<State>>,
    query: extract::Query<Query>,
) -> Result<Response, CreateError> {
    let id = state.create(query.0.name, None)?;
    let link = format!("{}\r\n", state.link(&id));

    Ok(Response::new(Body::from(link)))
}
