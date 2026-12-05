use super::{err_not_found, peek};
use crate::args::Args;
use crate::state::{Download, State, TransferResult, Upload};
use axum::body::{Body, BodyDataStream, Bytes};
use axum::extract::{Path, State as AxumState};
use axum::http::{header, HeaderMap};
use axum::response::Response;
use axum::Error;
use futures::StreamExt;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::{task, time};
use tokio_stream::wrappers::ReceiverStream;
use ubyte::ByteUnit;

const CHUNK_TIMEOUT: Duration = Duration::from_secs(2 * 60);

pub async fn handle(
    state: AxumState<Arc<State>>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Response {
    if is_preview_bot(&headers) {
        println!("[{id}] link-preview bot ignored");

        return peek::handle(state, Path(id)).await;
    }

    let Some(Download { name, upload }) = state.download(&id) else {
        return err_not_found("no such connection found\r\n");
    };

    println!("[{id}] transfer started");

    let (chunks_tx, chunks_rx) = mpsc::channel(1);

    task::spawn(transfer(state.0.clone(), id, upload, chunks_tx));

    let mut response = Response::builder();

    if let Some(name) = name {
        response = response.header(header::CONTENT_DISPOSITION, content_disposition(&name));
    }

    response
        .body(Body::from_stream(ReceiverStream::new(chunks_rx)))
        .unwrap()
}

fn is_preview_bot(headers: &HeaderMap) -> bool {
    const BOTS: &[&str] = &[
        "discordbot",
        "facebookexternalhit",
        "linkedinbot",
        "mastodon",
        "mattermost",
        "skypeuripreview",
        "slackbot",
        "synapse",
        "telegrambot",
        "twitterbot",
        "whatsapp",
        "zulip",
    ];

    headers
        .get(header::USER_AGENT)
        .and_then(|ua| ua.to_str().ok())
        .is_some_and(|ua| {
            let ua = ua.to_lowercase();

            BOTS.iter().any(|bot| ua.contains(bot))
        })
}

async fn transfer(
    state: Arc<State>,
    id: String,
    upload: Upload,
    chunks_tx: mpsc::Sender<Result<Bytes, Error>>,
) {
    let Upload {
        mut body,
        on_completed,
    } = upload;

    let mut size = 0;
    let result = stream(state.args(), &mut body, &chunks_tx, &mut size).await;

    _ = on_completed.send(result);

    println!(
        "[{id}] connection closed after {}: {}; active connections: {}",
        ByteUnit::Byte(size),
        result.err().unwrap_or("transfer completed"),
        state.connections(),
    );
}

async fn stream(
    args: &Args,
    body: &mut BodyDataStream,
    chunks_tx: &mpsc::Sender<Result<Bytes, Error>>,
    size: &mut u64,
) -> TransferResult {
    loop {
        let chunk = time::timeout(CHUNK_TIMEOUT, body.next())
            .await
            .map_err(|_| "timed-out retrieving the next chunk")?;

        let Some(chunk) = chunk else {
            return Ok(());
        };

        let failed = chunk.is_err();

        if let Ok(chunk) = &chunk {
            *size += chunk.len() as u64;

            if *size > args.max_transfer_size {
                return Err("reached transfer size limit");
            }
        }

        time::timeout(CHUNK_TIMEOUT, chunks_tx.send(chunk))
            .await
            .map_err(|_| "timed-out sending the current chunk")?
            .map_err(|_| "transfer abandoned")?;

        if failed {
            return Err("upload interrupted");
        }
    }
}

fn content_disposition(name: &str) -> String {
    let fallback: String = name
        .chars()
        .map(|c| match c {
            ' '..='~' if !matches!(c, '"' | '\\' | '/') => c,
            _ => '_',
        })
        .collect();

    let encoded = utf8_percent_encode(name, NON_ALPHANUMERIC);

    format!("attachment; filename=\"{fallback}\"; filename*=UTF-8''{encoded}")
}
