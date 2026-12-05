mod args;
mod http;
mod state;

use self::args::Args;
use self::state::State;
use anyhow::Result;
use axum::routing::{get, post};
use axum::Router;
use clap::Parser;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    println!(r#"      _    _      _         "#);
    println!(r#"     | |  (_)    | |        "#);
    println!(r#"  ___| | ___  ___| | ____ _ "#);
    println!(r#" / __| |/ / |/ __| |/ / _` |"#);
    println!(r#" \__ \   <| | (__|   < (_| |"#);
    println!(r#" |___/_|\_\_|\___|_|\_\__,_|"#);
    println!();
    println!("ready, listening at {}", args.listen);
    println!();

    let listener = TcpListener::bind(&args.listen).await?;
    let state = State::new(args);

    let app = Router::new()
        .route(
            "/",
            get(http::index::handle)
                .post(http::send::handle)
                .put(http::send::handle),
        )
        .route("/reserve", post(http::reserve::handle))
        .route(
            "/{id}",
            get(http::recv::handle)
                .head(http::peek::handle)
                .put(http::upload::handle),
        )
        .with_state(state);

    axum::serve(listener, app).await?;

    Ok(())
}
