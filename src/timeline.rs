use crate::{
    config::Config,
    voice::{self, VoiceJob},
};
use anyhow::{Context, Result};
use nostr_sdk::prelude::*;
use once_cell::sync::Lazy;
use regex::Regex;
use rodio::{DeviceSinkBuilder, Player};
use std::sync::Arc;
use tokio::{select, sync::mpsc};
use tokio_util::sync::CancellationToken;

static URL_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"https?://[A-Za-z0-9\-\._~:/\?#\[\]@!\$&'\(\)\*\+,;=%]+").unwrap());
static NOSTR_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"nostr:[a-z0-9]+").unwrap());

pub async fn run(config: Arc<Config>, cancel: CancellationToken) -> Result<()> {
    // プレイヤーオブジェクトを作成
    let handle =
        DeviceSinkBuilder::open_default_sink().context("failed to open default audio stream")?;
    let player = Player::connect_new(&handle.mixer());

    // 読み上げジョブ設定
    let (tx, mut rx) = mpsc::channel::<VoiceJob>(100);
    let tx_config = Arc::clone(&config);
    let http_client = reqwest::Client::new();
    tokio::spawn(async move {
        while let Some(job) = rx.recv().await {
            if let Err(err) = voice::play_voice(&player, &http_client, &tx_config, &job.text).await
            {
                tracing::warn!("voice failed: {err}");
            }
        }

        tracing::info!("voice worker stopped");
    });

    // クライアント設定
    let nostr_client = nostr_sdk::Client::default();
    for url in &config.relay_urls {
        nostr_client
            .add_read_relay(url)
            .await
            .context("failed to add relay")?;
    }

    nostr_client.connect().await;
    tracing::info!("nostr client connected");

    let filter = Filter::new().kind(Kind::TextNote).since(Timestamp::now());
    nostr_client
        .subscribe(filter, None)
        .await
        .context("failed to subscribe timeline")?;

    loop {
        select! {
            result = nostr_client.handle_notifications(|notification| {
                let tx = tx.clone();
                async move {
                    match notification {
                        RelayPoolNotification::Event { event, .. } => {
                            let content = sanitize(&event.content);
                            tracing::debug!("sanitized: {}", content);

                            // 投稿内容を読み上げ
                            if let Err(err) = tx.send(VoiceJob { text: content }).await {
                                tracing::warn!("failed to send job: {err}");
                            }
                        }
                        _ => (),
                    };
                    Ok(false)
                }
            }) => {
                result?;
            }
            _ = cancel.cancelled() => {
                tracing::info!("nostr client shutting down");
                break;
            }
        }
    }

    drop(tx);
    nostr_client.unsubscribe_all().await;
    nostr_client.disconnect().await;

    Ok(())
}

fn sanitize(content: &str) -> String {
    let content = content.replace("\n", " ");
    let content = URL_RE.replace_all(&content, "");
    let content = NOSTR_RE.replace_all(&content, "");
    content.to_string()
}
