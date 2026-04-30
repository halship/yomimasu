use std::{fs, path::PathBuf};

use anyhow::{Context, anyhow};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct NostrConfig {
    pub relay_urls: Vec<String>,
    pub npub: String,
    pub use_follow_list: bool,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SpeechConfig {
    pub api_url: String,
    pub speaker: i32,
    pub queue_size: usize,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    pub nostr: NostrConfig,
    pub speech: SpeechConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            nostr: NostrConfig {
                relay_urls: vec!["wss://yabu.me/".to_string()],
                npub: "".to_string(),
                use_follow_list: false,
            },
            speech: SpeechConfig {
                api_url: "http://localhost:50021".to_string(),
                speaker: 3,
                queue_size: 3,
            },
        }
    }
}

impl Config {
    pub fn load(path: Option<PathBuf>) -> anyhow::Result<Self> {
        if let Some(path) = &path {
            let content = fs::read_to_string(path)
                .with_context(|| format!("failed to read config: {}", path.display()))?;
            let config = toml::from_str(&content).context("invalid config")?;
            return Ok(config);
        }

        let mut config_dir =
            dirs::config_local_dir().ok_or_else(|| anyhow!("no system config directory"))?;
        config_dir.push("yomimasu");

        let mut path = config_dir.clone();
        path.push("config.toml");

        if !fs::exists(&config_dir)? {
            fs::create_dir(config_dir).context("failed to create config directory")?;
        }

        if fs::exists(&path)? {
            let content = fs::read_to_string(&path)
                .with_context(|| format!("failed to read config: {}", path.display()))?;
            let config = toml::from_str(&content).context("invalid config")?;
            Ok(config)
        } else {
            let config = Config::default();
            let content = toml::to_string_pretty(&config)?;
            fs::write(&path, content).context("failed to write default config")?;
            Ok(config)
        }
    }
}

pub fn create_config_file() -> anyhow::Result<Config> {
    let mut config_dir =
        dirs::config_local_dir().ok_or_else(|| anyhow!("no system config directory"))?;
    config_dir.push("yomimasu");

    let mut path = config_dir.clone();
    path.push("config.toml");

    if !fs::exists(&config_dir)? {
        fs::create_dir(config_dir).context("failed to create config directory")?;
    }

    let config = Config::default();
    let content = toml::to_string_pretty(&config)?;
    fs::write(&path, content).context("failed to write default config")?;
    Ok(config)
}
