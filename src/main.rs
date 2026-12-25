#![feature(formatting_options)]

use std::io;
use crate::worker::WorkerRegistry;

mod log;
mod config;
mod worker;

#[tokio::main]
pub async fn main() -> io::Result<()> {
    let args = config::Args::get();

    crate::info!("Args: {args:#?}");

    let app = axum::Router::new()
        .with_state(WorkerRegistry::new())
        .layer(axum::middleware::from_fn(log::log));

    args.bind.clone()
        .listen(app).await?;

    Ok(())
}
