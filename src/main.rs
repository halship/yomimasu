use std::sync::Arc;

use crate::{
    cli::Args,
    config::{Config, create_config_file},
};
use anyhow::Context;
use clap::Parser;
use tokio::select;
use tokio_util::sync::CancellationToken;
use tracing_subscriber::EnvFilter;

mod cli;
mod config;
mod timeline;
mod voice;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    rustls::crypto::ring::default_provider()
        .install_default()
        .expect("failed to install rustls crypto provider");

    let args = Args::parse();

    if args.create_config_file {
        create_config_file()?;
        println!("success to create config file");
        return Ok(());
    }

    let config = Arc::new(Config::load(args.config)?);

    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_writer(std::io::stderr)
        .init();

    let cancel = CancellationToken::new();

    let nostr_task = {
        let cancel = cancel.clone();
        let config = config.clone();
        tokio::spawn(async move { timeline::run(config, cancel).await })
    };

    select! {
        _ = shutdown_signal() => {
            tracing::info!("shutdown signal received");
            cancel.cancel();
        }
        result = nostr_task => {
            match result {
                Ok(Ok(())) => {
                    tracing::info!("nostr task finished");
                }
                Ok(Err(err)) => {
                    tracing::error!(error = ?err, "nostr task failed");
                    cancel.cancel();
                    return Err(err);
                }
                Err(join_err) => {
                    cancel.cancel();
                    return Err(join_err).context("nostr task panicked");
                }
            }
        }
    }

    tracing::info!("shutdown complete");

    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to listen for ctrl-c");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to listen for SIGTERM")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
