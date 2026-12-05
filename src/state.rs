use crate::args::Args;
use axum::body::{Body, BodyDataStream};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::oneshot;
use tokio::{task, time};

const MAX_NAME_LEN: usize = 1024;
const INTENT_TIMEOUT: Duration = Duration::from_secs(15 * 60);
const RESERVE_TIMEOUT: Duration = Duration::from_secs(15);

pub type TransferResult = Result<(), &'static str>;

pub struct State {
    args: Args,
    conns: Mutex<HashMap<String, Conn>>,
}

impl State {
    pub fn new(args: Args) -> Arc<Self> {
        let this = Arc::new(Self {
            args,
            conns: Default::default(),
        });

        task::spawn({
            let this = Arc::downgrade(&this);

            async move {
                let mut interval = time::interval(Duration::from_secs(1));

                loop {
                    interval.tick().await;

                    let Some(this) = this.upgrade() else {
                        break;
                    };

                    this.reap_conns();
                }
            }
        });

        this
    }

    pub fn args(&self) -> &Args {
        &self.args
    }

    pub fn link(&self, id: &str) -> String {
        match &self.args.remote {
            Some(remote) => format!("{remote}/{id}"),
            None => id.to_owned(),
        }
    }

    pub fn connections(&self) -> usize {
        self.conns.lock().unwrap().len()
    }

    pub fn create(
        &self,
        name: Option<String>,
        upload: Option<Upload>,
    ) -> Result<String, CreateError> {
        if name.as_ref().is_some_and(|name| name.len() > MAX_NAME_LEN) {
            return Err(CreateError::NameTooLong);
        }

        let mut conns = self.conns.lock().unwrap();

        if conns.len() >= self.args.max_connections {
            return Err(CreateError::TooManyConns);
        }

        let id = (0..64)
            .map(|_| names::Generator::default().next().unwrap())
            .find(|id| !conns.contains_key(id))
            .ok_or(CreateError::NoFreeId)?;

        conns.insert(
            id.clone(),
            Conn {
                name,
                created_at: Instant::now(),
                upload,
            },
        );

        println!(
            "[{id}] connection created; active connections: {}",
            conns.len()
        );

        Ok(id)
    }

    pub fn upload(
        &self,
        id: &str,
        body: BodyDataStream,
    ) -> Option<oneshot::Receiver<TransferResult>> {
        let mut conns = self.conns.lock().unwrap();
        let conn = conns.get_mut(id)?;

        if conn.upload.is_some() {
            return None;
        }

        let (upload, on_completed) = Upload::new(body);

        conn.upload = Some(upload);

        Some(on_completed)
    }

    pub fn peek(&self, id: &str) -> bool {
        self.conns
            .lock()
            .unwrap()
            .get(id)
            .is_some_and(|conn| conn.upload.is_some())
    }

    pub fn download(&self, id: &str) -> Option<Download> {
        let mut conns = self.conns.lock().unwrap();

        let upload = conns.get_mut(id)?.upload.take()?;
        let name = conns.remove(id)?.name;

        Some(Download { name, upload })
    }

    fn reap_conns(&self) {
        let mut conns = self.conns.lock().unwrap();

        let expired: Vec<_> = conns
            .iter()
            .filter(|(_, conn)| {
                let timeout = if conn.upload.is_none() {
                    RESERVE_TIMEOUT
                } else {
                    INTENT_TIMEOUT
                };

                conn.created_at.elapsed() >= timeout
            })
            .map(|(id, _)| id.clone())
            .collect();

        for id in expired {
            conns.remove(&id);

            println!(
                "[{id}] connection reaped; active connections: {}",
                conns.len()
            );
        }
    }
}

struct Conn {
    name: Option<String>,
    created_at: Instant,
    upload: Option<Upload>,
}

pub struct Upload {
    pub body: BodyDataStream,
    pub on_completed: oneshot::Sender<TransferResult>,
}

impl Upload {
    pub fn new(body: BodyDataStream) -> (Self, oneshot::Receiver<TransferResult>) {
        let (on_completed_tx, on_completed_rx) = oneshot::channel();

        let this = Self {
            body,
            on_completed: on_completed_tx,
        };

        (this, on_completed_rx)
    }
}

pub struct Download {
    pub name: Option<String>,
    pub upload: Upload,
}

#[derive(Debug)]
pub enum CreateError {
    NameTooLong,
    TooManyConns,
    NoFreeId,
}

impl IntoResponse for CreateError {
    fn into_response(self) -> Response {
        let reason = match self {
            CreateError::NameTooLong => {
                return Response::builder()
                    .status(StatusCode::BAD_REQUEST)
                    .body(Body::from(format!(
                        "file name too long (max {MAX_NAME_LEN} bytes)\r\n"
                    )))
                    .unwrap();
            }

            CreateError::TooManyConns => "too many active connections",
            CreateError::NoFreeId => "failed to generate name",
        };

        println!("[-] connection rejected ({reason})");

        Response::builder()
            .status(StatusCode::SERVICE_UNAVAILABLE)
            .body(Body::from(format!(
                "server overloaded ({reason}), please try again later\r\n"
            )))
            .unwrap()
    }
}
