use crate::{
    config::Config,
    voice::{self, VoiceJob},
};
use anyhow::{Context, Result};
use nostr_sdk::prelude::*;
use once_cell::sync::Lazy;
use regex::Regex;
use rodio::{DeviceSinkBuilder, Player};
use std::{collections::HashSet, sync::Arc, time::Duration};
use tokio::{
    select,
    sync::mpsc::error::TrySendError,
    sync::{Mutex, mpsc},
};
use tokio_util::sync::CancellationToken;

static URL_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"https?://[A-Za-z0-9\-\._~:/\?#\[\]@!\$&'\(\)\*\+,;=%]+").unwrap());
static NOSTR_RE: Lazy<Regex> = Lazy::new(|| Regex::new(r"nostr:[a-z0-9]+").unwrap());

pub async fn run(config: Arc<Config>, cancel: CancellationToken) -> Result<()> {
    // プレイヤーオブジェクトを作成
    let mut handle =
        DeviceSinkBuilder::open_default_sink().context("failed to open default audio stream")?;
    handle.log_on_drop(false);
    let player = Player::connect_new(&handle.mixer());

    // 読み上げジョブ設定
    let (tx, mut rx) = mpsc::channel::<VoiceJob>(config.speech.queue_size);
    let tx_config = Arc::clone(&config);
    let http_client = reqwest::Client::new();
    tokio::spawn(async move {
        while let Some(job) = rx.recv().await {
            if let Err(err) =
                voice::play_voice(&player, &http_client, &tx_config.speech, &job.text).await
            {
                tracing::warn!("voice failed: {err}");
            }
        }

        tracing::info!("voice worker stopped");
    });

    // クライアント設定
    let nostr_client = nostr_sdk::Client::default();
    for url in &config.nostr.relay_urls {
        nostr_client
            .add_read_relay(url)
            .await
            .context("failed to add relay")?;
    }

    nostr_client.connect().await;
    tracing::info!("nostr client connected");

    // 既存イベント管理セット
    let event_ids: Arc<Mutex<HashSet<EventId>>> = Arc::new(Mutex::new(HashSet::new()));

    let filter = if config.nostr.use_follow_list {
        let follow_list = get_follow_list(&nostr_client, &config).await?;
        tracing::info!("followees count: {}", follow_list.len());

        Filter::new()
            .kind(Kind::TextNote)
            .since(Timestamp::now())
            .authors(follow_list)
    } else {
        Filter::new().kind(Kind::TextNote).since(Timestamp::now())
    };

    nostr_client
        .subscribe(filter, None)
        .await
        .context("failed to subscribe timeline")?;

    loop {
        select! {
            result = nostr_client.handle_notifications(|notification| {
                let tx = tx.clone();
                let event_ids = event_ids.clone();

                async move {
                    match notification {
                        RelayPoolNotification::Event { event, .. } => {
                            let mut event_ids = event_ids.lock().await;
                            if event_ids.contains(&event.id) {
                                return Ok(false);
                            } else {
                                event_ids.insert(event.id);
                            }

                            let content = sanitize(&event.content);
                            tracing::debug!("sanitized: {}", content);

                            // 投稿内容を読み上げ
                            let job = VoiceJob { text: content };
                            match tx.try_send(job) {
                                Ok(_) => {},
                                Err(TrySendError::Full(_job)) => {
                                    tracing::warn!("full speech queue");
                                }
                                Err(TrySendError::Closed(_job)) => {
                                    tracing::warn!("closed speech queue");
                                }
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

async fn get_follow_list(
    nostr_client: &nostr_sdk::Client,
    config: &Config,
) -> Result<Vec<PublicKey>> {
    let pubkey = PublicKey::parse(&config.nostr.npub).context("invalid npub")?;
    let filter = Filter::new().author(pubkey).kind(Kind::ContactList);

    let events = nostr_client
        .fetch_events_from(
            config.nostr.relay_urls.as_slice(),
            filter,
            Duration::from_secs(3),
        )
        .await
        .context("failed to fetch follow list")?;

    let event = events.iter().max_by_key(|event| event.created_at);

    match event {
        Some(event) => {
            let result = event
                .tags
                .iter()
                .filter(|tag| tag.kind() == TagKind::p())
                .filter_map(|tag| tag.content())
                .filter_map(|hex| PublicKey::from_hex(hex).ok())
                .collect();
            Ok(result)
        }
        None => Ok(Vec::new()),
    }
}
