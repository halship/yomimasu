use crate::config::Config;
use anyhow::{Context, Result};
use nostr_sdk::prelude::*;
use once_cell::sync::Lazy;
use regex::Regex;
use tokio::select;
use tokio_util::sync::CancellationToken;

static URL_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"https?://[A-Za-z0-9\-\._~:/\?#\[\]@!\$&'\(\)\*\+,;=%]+").unwrap());
static NOSTR_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"nostr:[a-z0-9]+").unwrap());

pub async fn run(config: &Config, cancel: CancellationToken) -> Result<()> {
    let client = Client::default();

    for url in &config.relay_urls {
        client
            .add_read_relay(url)
            .await
            .context("failed to add relay")?;
    }

    client.connect().await;
    tracing::info!("nostr client connected");

    let filter = Filter::new().kind(Kind::TextNote).since(Timestamp::now());
    client
        .subscribe(filter, None)
        .await
        .context("failed to subscribe timeline")?;

    client
        .handle_notifications(|notification| async move {
            match notification {
                RelayPoolNotification::Event { event, .. } => {
                    let content = sanitize(&event.content);
                    tracing::debug!("sanitized: {}", content);
                    // TODO: 読み上げ
                }
                _ => (),
            };
            Ok(false)
        })
        .await?;

    loop {
        select! {
            _ = cancel.cancelled() => {
                tracing::info!("nostr client shutting down");

                client.unsubscribe_all().await;
                client.disconnect().await;

                break;
            }
        }
    }

    Ok(())
}

fn sanitize(content: &str) -> String {
    let content = content.replace("\n", " ");
    let content = URL_RE.replace_all(&content, "");
    let content = NOSTR_RE.replace_all(&content, "");
    content.to_string()
}
