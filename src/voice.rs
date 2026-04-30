use crate::config::SpeechConfig;
use anyhow::Context;
use reqwest::Client;
use rodio::{Decoder, Player, Source, source::Zero};
use std::{io::Cursor, time::Duration};
use tokio::sync::mpsc::Receiver;

pub struct VoiceJob {
    pub text: String,
}

pub async fn run_voice_job(
    mut rx: Receiver<VoiceJob>,
    player: &Player,
    client: &Client,
    config: &SpeechConfig,
) {
    while let Some(job) = rx.recv().await {
        if let Err(err) = play_voice(player, client, config, &job.text).await {
            tracing::warn!("voice failed: {err}");
        }
    }

    tracing::info!("voice worker stopped");
}

async fn play_voice(
    player: &Player,
    client: &Client,
    config: &SpeechConfig,
    text: &str,
) -> anyhow::Result<()> {
    let audio_query = get_audio_query(client, config, text).await?;
    let voice_data = get_synthesis(client, config, audio_query).await?;
    let cursor = Cursor::new(voice_data);
    let source = Decoder::new(cursor).context("failed to decode voice data")?;

    let channels = source.channels();
    let sample_rate = source.sample_rate();

    let before = Zero::new(channels, sample_rate).take_duration(Duration::from_millis(100));
    let after = Zero::new(channels, sample_rate).take_duration(Duration::from_millis(200));

    player.append(before);
    player.append(source);
    player.append(after);

    Ok(())
}

async fn get_audio_query(
    client: &Client,
    config: &SpeechConfig,
    text: &str,
) -> anyhow::Result<String> {
    let params = [("text", text), ("speaker", &config.speaker.to_string())];
    let res = client
        .post(format!("{}/audio_query", config.api_url))
        .query(&params)
        .send()
        .await
        .context("failed to send post request")?;

    res.text().await.context("failed to get response text")
}

async fn get_synthesis(
    client: &Client,
    config: &SpeechConfig,
    audio_query: String,
) -> anyhow::Result<Vec<u8>> {
    let params = [("speaker", &config.speaker.to_string())];
    let res = client
        .post(format!("{}/synthesis", config.api_url))
        .query(&params)
        .body(audio_query)
        .send()
        .await
        .context("failed to send post request")?;

    let bytes = res.bytes().await.context("failed to get response bytes")?;
    Ok(bytes.to_vec())
}
