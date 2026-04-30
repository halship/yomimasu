use std::{fs, path::PathBuf};

use anyhow::{Context, Result, anyhow};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    pub relay_urls: Vec<String>,
    pub npub: String,
    pub use_follow_list: bool,
    pub voicevox_api_url: String,
    pub voicevox_speaker: i32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            relay_urls: vec!["wss://yabu.me/".to_string()],
            npub: "".to_string(),
            use_follow_list: false,
            voicevox_api_url: "http://localhost:50021".to_string(),
            voicevox_speaker: 3,
        }
    }
}

impl Config {
    pub fn load(path: Option<PathBuf>) -> Result<Self> {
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
