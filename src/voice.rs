use crate::config::Config;
use anyhow::{Context, Result};
use reqwest::Client;
use rodio::{Decoder, Player, Source, source::Zero};
use std::{io::Cursor, time::Duration};

pub struct VoiceJob {
    pub text: String,
}

pub async fn play_voice(
    player: &Player,
    client: &Client,
    config: &Config,
    text: &str,
) -> Result<()> {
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

pub async fn get_audio_query(client: &Client, config: &Config, text: &str) -> Result<String> {
    let params = [
        ("text", text),
        ("speaker", &config.voicevox_speaker.to_string()),
    ];
    let res = client
        .post(format!("{}/audio_query", config.voicevox_api_url))
        .query(&params)
        .send()
        .await
        .context("failed to send post request")?;

    res.text().await.context("failed to get response text")
}

pub async fn get_synthesis(
    client: &Client,
    config: &Config,
    audio_query: String,
) -> Result<Vec<u8>> {
    let params = [("speaker", &config.voicevox_speaker.to_string())];
    let res = client
        .post(format!("{}/synthesis", config.voicevox_api_url))
        .query(&params)
        .body(audio_query)
        .send()
        .await
        .context("failed to send post request")?;

    let bytes = res.bytes().await.context("failed to get response bytes")?;
    Ok(bytes.to_vec())
}
